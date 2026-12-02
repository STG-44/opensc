//! Progress for the peaceful arrival route in CH01.
use super::interaction::{Action, Feedback};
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
}

impl Progress {
    pub fn is_valid(&self) -> bool {
        self.documents
            .iter()
            .all(|action| action.document_id().is_some())
            && (!self.reported || self.completed() == OBJECTIVES.len())
    }

    fn completed(&self) -> usize {
        ARRIVAL_ACTIONS[..3]
            .iter()
            .take_while(|action| self.documents.contains(action))
            .count()
            + usize::from(self.reported)
    }

    pub fn use_action(&mut self, action: Action) -> Feedback {
        match action {
            Action::Report if self.reported => Feedback::AlreadyReported,
            Action::Report if self.completed() < 3 => Feedback::MissingObjectives,
            Action::Report => {
                self.reported = true;
                Feedback::Reported
            }
            Action::Cover => Feedback::InCover,
            document if self.documents.insert(document) => Feedback::Read(document),
            _ => Feedback::AlreadyRead,
        }
    }

    pub fn report(&self) -> serde_json::Value {
        let completed = self.completed();
        serde_json::json!({
            "id": "CH01",
            "status": if self.reported { "completed" } else { "active" },
            "objectives": OBJECTIVES.iter().enumerate().map(|(index, (id, _, _))| {
                let status = match index.cmp(&completed) {
                    std::cmp::Ordering::Less => "completed",
                    std::cmp::Ordering::Equal => "active",
                    std::cmp::Ordering::Greater => "locked",
                };
                serde_json::json!({ "id": id, "status": status })
            }).collect::<Vec<_>>(),
            "base_lease": completed >= 2,
            "manifest_mismatch": completed >= 3,
            "next_lead": self.reported.then_some("archivist"),
        })
    }

    pub fn journal(&self, russian: bool) -> String {
        if self.reported {
            return if russian {
                "Прибытие завершено\nШтаб принят. Следующая зацепка — архивариус."
            } else {
                "Arrival complete\nThe team has a base and a lead on the archivist."
            }
            .into();
        }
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
