//! Progress for the peaceful arrival route in CH01.
use super::{
    blockout::Revisit,
    interaction::{Action, Feedback},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Deserialize)]
pub(super) enum Chapter {
    #[serde(rename = "CH01")]
    Arrival,
}

pub(super) const ARRIVAL_ACTIONS: [Action; 4] = [
    Action::Lease,
    Action::Inventory,
    Action::Manifest,
    Action::Report,
];

const OBJECTIVES: [(&str, &str, &str); 4] = [
    (
        "CH01.main.01",
        "Ознакомиться с договором аренды",
        "Review the lease",
    ),
    (
        "CH01.main.02",
        "Зарегистрировать имущество",
        "Register the property",
    ),
    (
        "CH01.main.03",
        "Сопоставить документы об архиве",
        "Compare the archive records",
    ),
    ("CH01.main.04", "Доложить команде", "Report to the team"),
];

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Progress {
    pub documents: BTreeSet<Action>,
    reported: bool,
    #[serde(default)]
    revisiting: bool,
    #[serde(default)]
    otto_lamp: OttoLamp,
    #[serde(default)]
    dry_room_offered: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum OttoLamp {
    #[default]
    Unknown,
    Requested,
    Repaired,
}

impl Progress {
    pub fn is_valid(&self) -> bool {
        self.documents
            .iter()
            .all(|action| action.document_id().is_some())
            && (!self.reported || self.completed() == OBJECTIVES.len())
            && (!self.revisiting || self.reported)
            && (!self.dry_room_offered || self.revisiting && self.otto_lamp_repaired())
    }

    pub fn reported(&self) -> bool {
        self.reported
    }

    pub fn revisiting(&self) -> bool {
        self.revisiting
    }

    pub fn begin_revisit(&mut self) -> bool {
        if !self.reported || self.revisiting {
            return false;
        }
        self.revisiting = true;
        true
    }

    pub fn dry_room_offered(&self) -> bool {
        self.dry_room_offered
    }

    pub fn met_otto(&self) -> bool {
        self.otto_lamp != OttoLamp::Unknown
    }

    pub fn lamp_requested(&self) -> bool {
        !self.revisiting && self.otto_lamp == OttoLamp::Requested
    }

    pub fn otto_lamp_repaired(&self) -> bool {
        self.otto_lamp == OttoLamp::Repaired
    }

    fn completed(&self) -> usize {
        ARRIVAL_ACTIONS[..3]
            .iter()
            .take_while(|action| self.documents.contains(action))
            .count()
            + usize::from(self.reported)
    }

    pub fn use_action(&mut self, action: Action, revisit: Option<Revisit>) -> Feedback {
        match action {
            Action::Report if self.reported => Feedback::AlreadyReported,
            Action::Report if self.completed() < 3 => Feedback::MissingObjectives,
            Action::Report => {
                self.reported = true;
                Feedback::Reported
            }
            Action::Cover => Feedback::InCover,
            Action::Otto if self.revisiting && self.otto_lamp_repaired() => {
                if revisit.is_some_and(|visit| visit.dry_room_available) {
                    self.dry_room_offered = true;
                    Feedback::OttoShelter
                } else {
                    Feedback::OttoThanks
                }
            }
            Action::Otto if self.revisiting => Feedback::OttoGreeting,
            Action::Otto if self.otto_lamp_repaired() => Feedback::OttoThanks,
            Action::Otto => {
                self.otto_lamp = OttoLamp::Requested;
                Feedback::OttoRequest
            }
            Action::RepairLamp if self.otto_lamp_repaired() => Feedback::LampAlreadyFixed,
            Action::RepairLamp if self.revisiting => Feedback::LampDark,
            Action::RepairLamp if self.otto_lamp == OttoLamp::Requested => {
                self.otto_lamp = OttoLamp::Repaired;
                Feedback::LampFixed
            }
            Action::RepairLamp => Feedback::AskOtto,
            document if self.documents.insert(document) => Feedback::Read(document),
            _ => Feedback::AlreadyRead,
        }
    }

    pub(super) fn base_lease(&self) -> bool {
        self.completed() >= 2
    }
    pub(super) fn manifest_mismatch(&self) -> bool {
        self.completed() >= 3
    }
    pub fn report(&self) -> serde_json::Value {
        let completed = self.completed();
        serde_json::json!({
            "id": "CH01",
            "status": if self.reported { "completed" } else { "active" },
            "visit": if self.revisiting { "return" } else { "arrival" },
            "objectives": OBJECTIVES.iter().enumerate().map(|(index, (id, _, _))| {
                let status = match index.cmp(&completed) {
                    std::cmp::Ordering::Less => "completed",
                    std::cmp::Ordering::Equal => "active",
                    std::cmp::Ordering::Greater => "locked",
                };
                serde_json::json!({ "id": id, "status": status })
            }).collect::<Vec<_>>(),
            "base_lease": self.base_lease(),
            "manifest_mismatch": self.manifest_mismatch(),
            "next_lead": self.reported.then_some("archivist"),
            "dry_room_offered": self.dry_room_offered,
            "side_objectives": [{
                "id": "CH01.side.01",
                "status": match self.otto_lamp {
                    OttoLamp::Repaired => "completed",
                    _ if self.revisiting => "skipped",
                    OttoLamp::Requested => "active",
                    OttoLamp::Unknown => "locked",
                },
            }],
        })
    }

    pub fn briefing(&self, russian: bool, campaign: bool) -> String {
        let intro = match (russian, self.revisiting, self.reported) {
            (true, true, _) if campaign => "Снова в Вальдбрюке. Проверьте пост у дороги.",
            (false, true, _) if campaign => "Back in Waldbrück. Check the roadside post.",
            (true, true, _) => "Снова в Вальдбрюке.\nОтто у дороги рядом со штабом.",
            (true, _, true) => "Вальдбрюк · доклад принят.\nМожно закончить дела у штаба.",
            (true, _, _) => {
                "Команда прибыла в Вальдбрюк.\nПримите штаб, проверьте имущество и доложите о находках."
            }
            (false, true, _) => "Back in Waldbrück.\nOtto is by the road near HQ.",
            (false, _, true) => {
                "Waldbrück · report delivered.\nYou can finish any errands near HQ."
            }
            (false, _, _) => {
                "The team has arrived in Waldbrück.\nTake over HQ, check the property and report your findings."
            }
        };
        let home = match (russian, self.revisiting || campaign) {
            (true, true) => "к дороге",
            (true, false) => "заново",
            (false, true) => "to reposition",
            (false, false) => "to restart",
        };
        if russian {
            format!(
                "M01 · ТИХАЯ ВОДА\n\n{intro}\n\nЛКМ — выбрать, идти, осмотреть\nK — командир · G — строй\nEnd / Ctrl — прямое управление\nWASD / ПКМ — камера\nHome — {home} · R — крыша\nF5 — сохранить · F9 — загрузить\nF6 — погода"
            )
        } else {
            format!(
                "M01 · STILL WATER\n\n{intro}\n\nClick to select, move or inspect\nK for commander · G to regroup\nEnd / Ctrl for direct control\nWASD / right drag to pan\nHome {home} · R for roof\nF5 to save · F9 to load\nF6 for weather"
            )
        }
    }

    pub fn journal(&self, russian: bool, can_return: bool) -> String {
        if self.revisiting {
            let title = if russian {
                "Свободный визит"
            } else {
                "Return visit"
            };
            let detail = match (russian, self.dry_room_offered) {
                (true, true) => "Отто предложил сухую подсобку.",
                (false, true) => "Otto offered the squad a dry room.",
                (true, false) => "Штаб принят. Запись об архиве сохранена.",
                (false, false) => "The lease and archive finding are recorded.",
            };
            return format!("{title}\n{detail}");
        }
        let mut text = if self.reported {
            let mut text = if russian {
                String::from("Прибытие завершено\nСледующая зацепка — архивариус.")
            } else {
                String::from("Arrival complete\nNext lead · the archivist")
            };
            if can_return {
                text.push_str(if russian {
                    "\nV — вернуться утром"
                } else {
                    "\nV to return in the morning"
                });
            }
            text
        } else {
            self.objectives(russian)
        };
        match self.otto_lamp {
            OttoLamp::Unknown => {}
            OttoLamp::Requested => text.push_str(if russian {
                "\nПо желанию · починить лампу"
            } else {
                "\nOptional · fix Otto's lamp"
            }),
            OttoLamp::Repaired => text.push_str(if russian {
                "\nЛампа Отто починена"
            } else {
                "\nOtto's lamp repaired"
            }),
        }
        text
    }

    fn objectives(&self, russian: bool) -> String {
        let completed = self.completed();
        let title = if russian {
            "Задачи"
        } else {
            "Objectives"
        };
        let mut text = format!("{title} · {completed}/{}", OBJECTIVES.len());
        for (_, ru, en) in &OBJECTIVES[completed..] {
            text.push_str("\n• ");
            text.push_str(if russian { ru } else { en });
        }
        if completed == OBJECTIVES.len() - 1 {
            text.push_str(if russian {
                "\nВ документах расходятся даты передачи архива."
            } else {
                "\nThe archive transfer dates differ."
            });
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::super::BUNDLED_LAYOUT;
    use super::*;

    fn visit() -> Revisit {
        let layout: serde_json::Value = serde_json::from_str(BUNDLED_LAYOUT).unwrap();
        serde_json::from_value(layout["revisit"].clone()).unwrap()
    }

    #[test]
    fn return_preserves_the_completed_chapter_with_or_without_help() {
        let visit = Some(visit());
        for helped in [false, true] {
            let mut p = Progress::default();
            assert!(!p.begin_revisit());
            assert_eq!(p.use_action(Action::RepairLamp, visit), Feedback::AskOtto);
            assert_eq!(p.use_action(Action::Otto, visit), Feedback::OttoRequest);
            assert_eq!(p.report()["side_objectives"][0]["status"], "active");
            let mut p: Progress = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
            if helped {
                assert_eq!(p.use_action(Action::RepairLamp, visit), Feedback::LampFixed);
                assert_eq!(
                    p.use_action(Action::RepairLamp, visit),
                    Feedback::LampAlreadyFixed
                );
                assert_eq!(p.use_action(Action::Otto, visit), Feedback::OttoThanks);
            }
            for action in ARRIVAL_ACTIONS {
                p.use_action(action, visit);
            }
            assert!(p.journal(true, true).contains("V —"));
            assert!(!p.journal(true, false).contains("V —"));
            assert!(p.begin_revisit());
            assert!(!p.begin_revisit());
            assert!(!p.journal(true, true).contains("V —"));
            assert_eq!(
                p.use_action(Action::Otto, visit),
                if helped {
                    Feedback::OttoShelter
                } else {
                    Feedback::OttoGreeting
                }
            );
            assert_eq!(
                p.use_action(Action::RepairLamp, visit),
                if helped {
                    Feedback::LampAlreadyFixed
                } else {
                    Feedback::LampDark
                }
            );
            assert_eq!(
                p.use_action(Action::Report, visit),
                Feedback::AlreadyReported
            );
            let report = p.report();
            assert!(p.is_valid());
            assert_eq!(
                report["side_objectives"][0]["status"],
                if helped { "completed" } else { "skipped" }
            );
            assert_eq!(report["dry_room_offered"], helped);
            assert_eq!(report["next_lead"], "archivist");
            let mut restored: Progress =
                serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
            restored.use_action(Action::Otto, visit);
            assert_eq!(restored.report(), report);
        }
    }

    #[test]
    fn no_offer_when_the_room_is_unavailable() {
        let mut p = Progress::default();
        let visit = Some(Revisit {
            dry_room_available: false,
            ..visit()
        });
        for action in [Action::Otto, Action::RepairLamp]
            .into_iter()
            .chain(ARRIVAL_ACTIONS)
        {
            p.use_action(action, visit);
        }
        assert!(p.begin_revisit());
        assert_eq!(p.use_action(Action::Otto, visit), Feedback::OttoThanks);
        assert!(!p.dry_room_offered);
    }

    #[test]
    fn legacy_progress_is_neutral_and_contradictory_visits_are_invalid() {
        let mut p: Progress = serde_json::from_str(r#"{"documents":[],"reported":false}"#).unwrap();
        assert!(p.is_valid());
        assert!(!p.revisiting());
        assert_eq!(p.otto_lamp, OttoLamp::Unknown);
        p.revisiting = true;
        assert!(!p.is_valid());
        p.revisiting = false;
        p.dry_room_offered = true;
        assert!(!p.is_valid());
    }
}
