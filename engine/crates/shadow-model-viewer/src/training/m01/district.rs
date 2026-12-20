//! A small, deterministic projection of the M01 contact. The scene clock
//! and weather are already checkpointed. Never advance a second NPC clock.
use super::{
    campaign::arrival_party,
    dialogue::{Exchange, Reply},
    interaction::{Action, Feedback},
    mission::Progress,
};
use crate::environment::Weather;
use serde::{Deserialize, Serialize};
use shadow_model_viewer::campaign::CharacterId;
use std::{collections::BTreeSet, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Contact {
    #[serde(rename = "NPC_OTTO")]
    Otto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Outfit {
    WorkCoat,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Routine {
    actor: Contact,
    outfit: Outfit,
    roadside: Vec<[u16; 2]>,
    daytime: [u16; 2],
    rain_limit: f32,
    snow_limit: f32,
    thunder_limit: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Activity {
    #[default]
    Roadside,
    IndoorWork,
    Sheltering,
    Home,
}

impl Routine {
    fn valid(&self) -> bool {
        let [start, end] = self.daytime;
        start < end
            && end <= 1440
            && !self.roadside.is_empty()
            && self
                .roadside
                .iter()
                .all(|&[a, b]| start <= a && a < b && b <= end)
            && self
                .roadside
                .windows(2)
                .all(|pair| pair[0][1] <= pair[1][0])
            && [self.rain_limit, self.snow_limit, self.thunder_limit]
                .iter()
                .all(|&n| n > 0. && n <= 1.)
    }
    fn activity(&self, minute: u16, rain: f32, snow: f32, thunder: f32) -> Activity {
        if !(self.daytime[0]..self.daytime[1]).contains(&minute) {
            return Activity::Home;
        }
        if !self
            .roadside
            .iter()
            .any(|&[start, end]| (start..end).contains(&minute))
        {
            return Activity::IndoorWork;
        }
        if rain >= self.rain_limit || snow >= self.snow_limit || thunder >= self.thunder_limit {
            return Activity::Sheltering;
        }
        Activity::Roadside
    }
}

fn routine() -> &'static Routine {
    static PROFILE: OnceLock<Routine> = OnceLock::new();
    PROFILE.get_or_init(|| {
        let data: Routine =
            serde_json::from_str(include_str!("../../../../../assets/m01/routine.json"))
                .expect("bundled M01 routine");
        assert!(data.valid(), "invalid M01 routine");
        data
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Encounter {
    Arrival,
    Return,
    ArrivalNotice,
    ReturnNotice,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct District {
    actor: Contact,
    outfit: Outfit,
    encounters: BTreeSet<Encounter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exchange: Option<Exchange>,
    #[serde(skip)]
    pub activity: Activity,
}

impl Default for District {
    fn default() -> Self {
        let r = routine();
        Self {
            actor: r.actor,
            outfit: r.outfit,
            encounters: BTreeSet::new(),
            exchange: None,
            activity: Activity::Roadside,
        }
    }
}

impl District {
    pub fn migrate(progress: &Progress) -> Self {
        let mut district = Self::default();
        if progress.met_otto() {
            district.encounters.insert(Encounter::Arrival);
        }
        if progress.dry_room_offered() {
            district.encounters.insert(Encounter::Return);
        }
        district
    }

    pub fn upgrade_dialogue(&mut self, p: &Progress) -> Result<(), &'static str> {
        if self.exchange.is_some() {
            return Err("unexpected exchange in older campaign");
        }
        if p.met_otto() {
            self.exchange = Some(Exchange {
                speaker: None,
                reply: Reply::Accept,
            });
        }
        Ok(())
    }

    pub fn answer(&self) -> Option<Reply> {
        self.exchange.map(|e| e.reply)
    }

    pub fn valid(&self, p: &Progress) -> bool {
        let has = |event| self.encounters.contains(&event);
        self.actor == routine().actor
            && self.outfit == routine().outfit
            && (self.exchange.is_some() == has(Encounter::Arrival))
            && self.exchange.is_none_or(|e| match e.speaker {
                Some(id) => arrival_party().contains(&id),
                None => e.reply == Reply::Accept,
            })
            && (p.met_otto() == (self.answer() == Some(Reply::Accept)))
            && (!p.dry_room_offered() || has(Encounter::Return))
            && (p.revisiting() || !(has(Encounter::Return) || has(Encounter::ReturnNotice)))
    }

    pub fn sync(&mut self, weather: &Weather) {
        let sample = weather.sample();
        let (rain, snow, thunder) = sample.precipitation();
        self.activity = routine().activity(sample.minute_of_day(), rain, snow, thunder);
    }

    // An absent contact leaves a notice at the same, navigable meeting point.
    // Reading it neither accepts the repair nor grants a later favour.
    pub fn approach(&mut self, returning: bool) -> Option<Feedback> {
        let present = self.activity == Activity::Roadside;
        if present && !returning {
            return match self.answer() {
                None | Some(Reply::Later) => Some(Feedback::OttoQuestion),
                Some(Reply::Decline) => Some(Feedback::OttoDeclined),
                Some(Reply::Accept) => None,
            };
        }
        self.encounters.insert(match (returning, present) {
            (false, true) => unreachable!(),
            (true, true) => Encounter::Return,
            (false, false) => Encounter::ArrivalNotice,
            (true, false) => Encounter::ReturnNotice,
        });
        match self.activity {
            Activity::Roadside => None,
            Activity::Sheltering => Some(Feedback::OttoSheltering),
            Activity::Home | Activity::IndoorWork => Some(Feedback::OttoAway),
        }
    }

    pub fn reply(
        &mut self,
        p: &mut Progress,
        speaker: CharacterId,
        reply: Reply,
    ) -> Option<Feedback> {
        if !arrival_party().contains(&speaker)
            || self.activity != Activity::Roadside
            || p.revisiting()
            || p.met_otto()
            || !matches!(self.answer(), None | Some(Reply::Later))
        {
            return None;
        }
        self.encounters.insert(Encounter::Arrival);
        self.exchange = Some(Exchange {
            speaker: Some(speaker),
            reply,
        });
        Some(match reply {
            Reply::Accept => p.use_action(Action::Otto, None),
            Reply::Decline => Feedback::OttoDeclined,
            Reply::Later => Feedback::OttoLater,
        })
    }

    pub fn report(&self, p: &Progress) -> serde_json::Value {
        serde_json::json!({
            "id":"M01","contact":self.actor,"activity":self.activity,
            "location":match self.activity {Activity::Home=>"home",Activity::IndoorWork=>"workplace",Activity::Sheltering=>"shelter",Activity::Roadside=>"otto"},
            "conversation":self.exchange,
            "outfit":self.outfit,"vehicle":null,"encounters":self.encounters,
            "remembered_help":p.otto_lamp_repaired().then_some("CH01.side.01"),
            "room_offered":p.dry_room_offered()
        })
    }
}

pub(super) fn notice(ru: bool) -> &'static str {
    static HOURS: OnceLock<[String; 2]> = OnceLock::new();
    &HOURS.get_or_init(|| {
        let time = |m: u16| format!("{:02}:{:02}", m / 60, m % 60);
        let hours = routine()
            .roadside
            .iter()
            .map(|&[a, b]| format!("{}–{}", time(a), time(b)))
            .collect::<Vec<_>>()
            .join(", ");
        [
            format!("Otto is usually here at {hours}."),
            format!("Отто бывает здесь в {hours}."),
        ]
    })[usize::from(ru)]
}

pub(super) fn hint(action: Action, activity: Activity, ru: bool) -> &'static str {
    if action == Action::Otto && activity != Activity::Roadside {
        if ru {
            "ЛКМ — прочесть записку Отто"
        } else {
            "Click to read Otto’s notice"
        }
    } else {
        action.hint(ru)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_intervals_are_ordered_and_interrupted_by_bad_weather() {
        let r = routine();
        for (minute, expected) in [
            (0, Activity::Home),
            (314, Activity::IndoorWork),
            (315, Activity::Roadside),
            (336, Activity::Roadside),
            (390, Activity::IndoorWork),
            (480, Activity::Roadside),
            (1140, Activity::Home),
        ] {
            assert_eq!(r.activity(minute, 0.18, 0., 0.), expected);
        }
        for (rain, snow, thunder) in [(1., 0., 0.), (0., 0.8, 0.), (0.1, 0., 0.4)] {
            assert_eq!(r.activity(480, rain, snow, thunder), Activity::Sheltering);
        }
        let mut broken: Routine =
            serde_json::from_str(include_str!("../../../../../assets/m01/routine.json")).unwrap();
        broken.roadside[0][1] = 500;
        assert!(!broken.valid());
    }

    #[test]
    fn visiting_the_notice_twice_never_counts_as_meeting_otto() {
        let mut district = District {
            activity: Activity::Sheltering,
            ..Default::default()
        };
        let p = Progress::default();
        for _ in 0..2 {
            assert_eq!(district.approach(false), Some(Feedback::OttoSheltering));
        }
        assert!(district.valid(&p));
        assert_eq!(district.encounters.len(), 1);
        assert!(!district.report(&p)["room_offered"].as_bool().unwrap());
        district.approach(true);
        assert!(!district.valid(&p));
    }
}
