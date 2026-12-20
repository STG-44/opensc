//! CH01 evidence is a reference to the original scene document. Reading a
//! paper and hearing the findings at the briefing are different receipts.
use super::{campaign::arrival_party, interaction::Action, mission::Progress};
use serde::{Deserialize, Serialize};
use shadow_model_viewer::campaign::CharacterId;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reading {
    document: Action,
    reader: CharacterId,
    revisit: bool,
    minute: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Briefing {
    speaker: Option<CharacterId>,
    recipients: Vec<CharacterId>,
    minute: u64,
}

impl Briefing {
    fn team(speaker: CharacterId, minute: u64) -> Self {
        Self {
            speaker: Some(speaker),
            recipients: arrival_party()
                .into_iter()
                .filter(|&id| id != speaker)
                .collect(),
            minute,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Archive {
    // Older saves establish discovery, without evidence of who read each paper.
    imported: BTreeSet<Action>,
    readings: Vec<Reading>,
    briefing: Option<Briefing>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Source {
    Read,
    Briefing,
    Unknown,
}

impl Archive {
    pub fn migrate(progress: &Progress, elapsed: u64) -> Self {
        Self {
            imported: progress.documents.clone(),
            readings: Vec::new(),
            briefing: progress.reported().then_some(Briefing {
                speaker: None,
                recipients: Vec::new(),
                minute: elapsed,
            }),
        }
    }

    pub fn read(&mut self, document: Action, reader: CharacterId, revisit: bool, minute: u64) {
        if self.source(document, reader) != Source::Read {
            self.readings.push(Reading {
                document,
                reader,
                revisit,
                minute,
            });
        }
    }

    pub fn deliver(&mut self, speaker: CharacterId, minute: u64) {
        self.briefing
            .get_or_insert_with(|| Briefing::team(speaker, minute));
    }

    pub fn source(&self, document: Action, reader: CharacterId) -> Source {
        if document.document_id().is_none() {
            return Source::Unknown;
        }
        if self
            .readings
            .iter()
            .any(|r| r.document == document && r.reader == reader)
        {
            Source::Read
        } else if self
            .briefing
            .as_ref()
            .is_some_and(|b| b.recipients.contains(&reader) || b.speaker == Some(reader))
        {
            Source::Briefing
        } else {
            Source::Unknown
        }
    }

    pub fn speaker(&self) -> Option<CharacterId> {
        self.briefing.as_ref()?.speaker
    }

    pub fn valid(&self, p: &Progress, elapsed: u64, current: u64) -> bool {
        let people = arrival_party();
        let mut seen = BTreeSet::new();
        let mut found = self.imported.clone();
        let mut previous = (false, 0);
        for r in &self.readings {
            let when = (r.revisit, r.minute);
            if !people.contains(&r.reader)
                || !p.documents.contains(&r.document)
                || !seen.insert((r.reader, r.document))
                || when < previous
                || when > (p.revisiting(), current)
            {
                return false;
            }
            if found.insert(r.document) && p.reported() && when > (false, elapsed) {
                return false;
            }
            previous = when;
        }
        if found != p.documents || p.reported() != self.briefing.is_some() {
            return false;
        }
        self.briefing.as_ref().is_none_or(|b| {
            b.minute == elapsed
                && (p.revisiting() || elapsed <= current)
                && match b.speaker {
                    Some(id) => people.contains(&id) && *b == Briefing::team(id, elapsed),
                    None => b.recipients.is_empty() && self.imported == p.documents,
                }
        })
    }

    pub fn report(&self, p: &Progress) -> serde_json::Value {
        let knowledge = arrival_party().map(|person| {
            let sources = p
                .documents
                .iter()
                .filter_map(|&d| d.document_id().map(|id| (id, self.source(d, person))))
                .collect::<std::collections::BTreeMap<_, _>>();
            serde_json::json!({"person":person, "sources":sources})
        });
        serde_json::json!({"history":self,"knowledge":knowledge})
    }
}

#[cfg(test)]
mod tests {
    use super::super::mission::ARRIVAL_ACTIONS;
    use super::*;

    #[test]
    fn the_briefing_shares_findings_without_adding_document_reads() {
        let [a, b] = arrival_party();
        let mut p = Progress::default();
        let mut log = Archive::default();
        for (i, document) in ARRIVAL_ACTIONS[..3].iter().copied().enumerate() {
            let reader = if i == 1 { b } else { a };
            p.use_action(document, None);
            log.read(document, reader, false, i as u64);
            log.read(document, reader, false, 5);
        }
        assert_eq!(log.readings.len(), 3);
        assert_eq!(log.source(Action::Manifest, b), Source::Unknown);
        assert_eq!(log.source(Action::Inventory, a), Source::Unknown);
        assert!(log.valid(&p, 0, 3));
        assert!(!log.valid(&p, 0, 1));
        p.use_action(Action::Report, None);
        assert!(!log.valid(&p, 3, 3));
        log.deliver(a, 3);
        log.deliver(b, 4);
        assert!(log.valid(&p, 3, 4));
        assert_eq!(log.source(Action::Manifest, b), Source::Briefing);
        assert_eq!(log.source(Action::Inventory, a), Source::Briefing);
        assert_eq!(log.source(Action::Lease, a), Source::Read);
        assert_eq!(
            log.source(Action::Lease, CharacterId::new(99).unwrap()),
            Source::Unknown
        );
        assert_eq!(log.source(Action::Otto, b), Source::Unknown);
        assert!(p.begin_revisit());
        log.read(Action::Lease, b, true, 1);
        assert!(log.valid(&p, 3, 1));
        assert_eq!(log.source(Action::Lease, b), Source::Read);
        let mut invalid = log.clone();
        invalid.readings.push(log.readings[3]);
        assert!(!invalid.valid(&p, 3, 1));
        log.briefing.as_mut().unwrap().recipients.push(b);
        assert!(!log.valid(&p, 3, 1));
        let old = Archive::migrate(&p, 3);
        assert!(old.valid(&p, 3, 0));
        assert_eq!(old.source(Action::Lease, a), Source::Unknown);
    }
}
