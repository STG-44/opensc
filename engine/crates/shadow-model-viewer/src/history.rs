//! Historical screening for the first native district. No renderer or file I/O.
use serde::Deserialize;
use std::collections::BTreeSet;

pub const M01_REGISTER: &str = include_str!("../../../assets/m01/history.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authenticity {
    Verified,
    Plausible,
    Pending,
    Fictional,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clearance {
    Pending,
    Cleared,
    Denied,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub id: String,
    pub locator: String,
    pub title: String,
    pub organization: String,
    pub accessed_on: String,
    pub evidence_scope: String,
    pub rights: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoricalProfile {
    pub asset_id: String,
    pub variant_id: String,
    pub content_kind: String,
    pub display_name_key: String,
    pub region_tags: Vec<String>,
    pub scenario: String,
    pub production_start: Option<u16>,
    pub production_end: Option<u16>,
    pub service_introduction: Option<u16>,
    pub available_from: Option<u16>,
    pub available_until: Option<u16>,
    pub references: Vec<String>,
    pub authenticity_status: Authenticity,
    pub license_status: Clearance,
    pub naming_clearance: Clearance,
    pub review: Option<String>,
    pub approved_exception: Option<ReviewException>,
    pub notes: String,
}

/// A review note can acknowledge imprecise dating for one placement.
/// It never authorizes an anachronism, a rejected asset or missing rights.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewException {
    pub approved_by: String,
    pub rationale: String,
    pub scenario: String,
    pub region: String,
    pub variant: String,
    pub year: u16,
    pub review_on: String,
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, b)| matches!(i, 4 | 7) || b.is_ascii_digit())
    {
        return false;
    }
    let year: u16 = value[..4].parse().unwrap();
    let month: u8 = value[5..7].parse().unwrap();
    let day: u8 = value[8..].parse().unwrap();
    let leap = year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100));
    let end = match month {
        2 => 28 + u8::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    year != 0 && (1..=end).contains(&day)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Register {
    pub version: u32,
    pub references: Vec<Reference>,
    pub profiles: Vec<HistoricalProfile>,
}

#[derive(Debug)]
pub struct Placement<'a> {
    pub asset: &'a str,
    pub variant: &'a str,
    pub year: u16,
    pub region: &'a str,
    pub scenario: &'a str,
    pub review_date: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Issue {
    UnknownVariant,
    WrongScenario,
    WrongRegion,
    OutOfPeriod,
    Rejected,
    PendingReview,
    MissingEvidence,
    Rights,
    Naming,
    DateUncertain,
    InvalidException,
    InvalidDate,
}

#[derive(Debug, Default)]
pub struct Screening {
    pub blockers: Vec<Issue>,
    pub warnings: Vec<Issue>,
}

impl Screening {
    pub fn development_allowed(&self) -> bool {
        !self.blockers.iter().any(|i| {
            matches!(
                i,
                Issue::UnknownVariant
                    | Issue::WrongScenario
                    | Issue::WrongRegion
                    | Issue::OutOfPeriod
                    | Issue::Rejected
                    | Issue::InvalidDate
            )
        })
    }
    pub fn release_ready(&self) -> bool {
        self.blockers.is_empty()
    }
}

impl Register {
    pub fn parse(json: &str) -> Result<Self, String> {
        let register: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if register.version != 1 || register.profiles.is_empty() {
            return Err("Invalid register version or empty register".into());
        }
        let mut sources = BTreeSet::new();
        for entry in &register.references {
            if !valid_date(&entry.accessed_on)
                || !sources.insert(entry.id.as_str())
                || [
                    &entry.id,
                    &entry.locator,
                    &entry.title,
                    &entry.organization,
                    &entry.accessed_on,
                    &entry.evidence_scope,
                    &entry.rights,
                ]
                .iter()
                .any(|s| s.trim().is_empty())
            {
                return Err(format!("Invalid or duplicate reference {}", entry.id));
            }
        }
        let mut identities = BTreeSet::new();
        for p in &register.profiles {
            let reversed =
                |from: Option<u16>, until: Option<u16>| from.zip(until).is_some_and(|(a, b)| a > b);
            if !identities.insert((&p.asset_id, &p.variant_id))
                || p.region_tags.is_empty()
                || [
                    &p.asset_id,
                    &p.variant_id,
                    &p.scenario,
                    &p.content_kind,
                    &p.display_name_key,
                    &p.notes,
                ]
                .into_iter()
                .chain(p.region_tags.iter())
                .any(|s| s.trim().is_empty())
                || p.references.iter().any(|id| !sources.contains(id.as_str()))
                || [
                    p.production_start,
                    p.production_end,
                    p.service_introduction,
                    p.available_from,
                    p.available_until,
                ]
                .contains(&Some(0))
                || reversed(p.production_start, p.production_end)
                || reversed(p.available_from, p.available_until)
                || reversed(p.service_introduction, p.available_until)
                || reversed(p.production_start, p.available_until)
            {
                return Err(format!(
                    "Invalid historical profile {} / {}",
                    p.asset_id, p.variant_id
                ));
            }
        }
        Ok(register)
    }

    /// Known years rule out impossible variants. A production end alone
    /// never removes a vehicle from circulation. Unknown years remain unknown.
    pub fn screen(&self, placement: &Placement<'_>) -> Screening {
        let mut report = Screening::default();
        let Some(p) = self
            .profiles
            .iter()
            .find(|p| p.asset_id == placement.asset && p.variant_id == placement.variant)
        else {
            report.blockers.push(Issue::UnknownVariant);
            return report;
        };
        if !valid_date(placement.review_date) || placement.year == 0 {
            report.blockers.push(Issue::InvalidDate);
        }
        if let Some(note) = &p.approved_exception
            && (note.approved_by.trim().is_empty()
                || note.rationale.trim().is_empty()
                || note.scenario != placement.scenario
                || note.region != placement.region
                || note.variant != placement.variant
                || note.year != placement.year
                || !valid_date(&note.review_on)
                || placement.review_date >= note.review_on.as_str())
        {
            report.blockers.push(Issue::InvalidException);
        }
        if p.scenario != placement.scenario {
            report.blockers.push(Issue::WrongScenario);
        }
        if !p.region_tags.iter().any(|tag| tag == placement.region) {
            report.blockers.push(Issue::WrongRegion);
        }
        let first = [p.production_start, p.service_introduction, p.available_from]
            .into_iter()
            .flatten()
            .max();
        if first.is_some_and(|year| year > placement.year)
            || p.available_until.is_some_and(|year| year < placement.year)
        {
            report.blockers.push(Issue::OutOfPeriod);
        }
        if first.is_none_or(|year| year == placement.year)
            || p.available_until == Some(placement.year)
        {
            report.warnings.push(Issue::DateUncertain);
        }
        if p.authenticity_status == Authenticity::Rejected
            || p.license_status == Clearance::Denied
            || p.naming_clearance == Clearance::Denied
        {
            report.blockers.push(Issue::Rejected);
        }
        if p.authenticity_status == Authenticity::Pending
            || p.review.as_ref().is_none_or(|s| s.trim().is_empty())
        {
            report.blockers.push(Issue::PendingReview);
        }
        if p.references.is_empty() {
            report.blockers.push(Issue::MissingEvidence);
        }
        if p.license_status != Clearance::Cleared {
            report.blockers.push(Issue::Rights);
        }
        if p.naming_clearance != Clearance::Cleared {
            report.blockers.push(Issue::Naming);
        }
        report
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn vehicle() -> Placement<'static> {
        Placement {
            asset: "vw-golf-ii",
            variant: "1.3",
            year: 1990,
            region: "DE-Harz",
            scenario: "CH01",
            review_date: "2026-12-19",
        }
    }

    fn ready_fixture() -> Register {
        let mut r = Register::parse(M01_REGISTER).unwrap();
        let profile = r
            .profiles
            .iter_mut()
            .find(|p| p.asset_id == vehicle().asset)
            .unwrap();
        profile.authenticity_status = Authenticity::Plausible;
        profile.review = Some("test fixture".into());
        profile.license_status = Clearance::Cleared;
        profile.naming_clearance = Clearance::Cleared;
        r
    }

    #[test]
    fn native_district_has_no_implicit_release_clearance() {
        let r = Register::parse(M01_REGISTER).unwrap();
        for profile in &r.profiles {
            let report = r.screen(&Placement {
                asset: &profile.asset_id,
                variant: &profile.variant_id,
                ..vehicle()
            });
            assert!(report.development_allowed());
            assert!(!report.release_ready());
            assert!(report.blockers.contains(&Issue::PendingReview));
            assert!(report.blockers.contains(&Issue::Rights));
            assert!(!report.blockers.contains(&Issue::MissingEvidence));
        }
    }

    #[test]
    fn period_tags_do_not_scrap_older_vehicles_at_the_end_of_production() {
        let r = ready_fixture();
        assert!(
            r.screen(&Placement {
                year: 1995,
                ..vehicle()
            })
            .release_ready()
        );
        for invalid in [
            Placement {
                year: 1982,
                ..vehicle()
            },
            Placement {
                region: "Unknown",
                ..vehicle()
            },
            Placement {
                variant: "later",
                ..vehicle()
            },
            Placement {
                scenario: "CH02",
                ..vehicle()
            },
            Placement {
                review_date: "2026-02-29",
                ..vehicle()
            },
        ] {
            assert!(!r.screen(&invalid).development_allowed());
        }
    }

    #[test]
    fn invalid_sources_and_duplicate_variants_fail_closed() {
        let mut value: serde_json::Value = serde_json::from_str(M01_REGISTER).unwrap();
        let first = value["profiles"][0].clone();
        value["profiles"].as_array_mut().unwrap().push(first);
        assert!(Register::parse(&value.to_string()).is_err());
        value["profiles"].as_array_mut().unwrap().pop();
        value["profiles"][0]["references"][0] = "bad-key".into();
        assert!(Register::parse(&value.to_string()).is_err());
    }

    #[test]
    fn fictional_assets_need_a_review_and_evidence_independent_of_rights() {
        let mut r = ready_fixture();
        let idx = r
            .profiles
            .iter()
            .position(|p| p.asset_id == vehicle().asset)
            .unwrap();
        r.profiles[idx].authenticity_status = Authenticity::Fictional;
        r.profiles[idx].references.clear();
        r.profiles[idx].review = None;
        let report = r.screen(&vehicle());
        assert_eq!(
            report.blockers,
            vec![Issue::PendingReview, Issue::MissingEvidence]
        );
        r.profiles[idx].license_status = Clearance::Denied;
        assert!(!r.screen(&vehicle()).development_allowed());
    }

    #[test]
    fn review_notes_expire_and_cannot_waive_date_or_rights() {
        let mut r = ready_fixture();
        let idx = r
            .profiles
            .iter()
            .position(|p| p.asset_id == vehicle().asset)
            .unwrap();
        r.profiles[idx].approved_exception = Some(ReviewException {
            approved_by: "fixture".into(),
            rationale: "uncertain month".into(),
            region: "DE-Harz".into(),
            scenario: "CH01".into(),
            variant: "1.3".into(),
            year: 1990,
            review_on: "2027-01-01".into(),
        });
        assert!(r.screen(&vehicle()).release_ready());
        for changed in [
            Placement {
                year: 1991,
                ..vehicle()
            },
            Placement {
                review_date: "2027-01-01",
                ..vehicle()
            },
        ] {
            assert!(
                r.screen(&changed)
                    .blockers
                    .contains(&Issue::InvalidException)
            );
        }
        r.profiles[idx].available_until = Some(1989);
        r.profiles[idx].license_status = Clearance::Pending;
        let report = r.screen(&vehicle());
        assert!(report.blockers.contains(&Issue::OutOfPeriod));
        assert!(report.blockers.contains(&Issue::Rights));
    }
}
