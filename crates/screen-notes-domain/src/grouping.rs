use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateGroup {
    Today,
    Yesterday,
    EarlierThisWeek,
    PreviousWeeks,
    Older,
}

/// Groups notes by creation date. Moving or reopening a note never affects
/// this classification because it uses the immutable `created_at`.
pub fn group_for(created: DateTime<Utc>, now: DateTime<Utc>) -> DateGroup {
    let today = now.date_naive();
    let created_day = created.date_naive();
    let age_days = today.signed_duration_since(created_day).num_days();
    match age_days {
        ..=0 => DateGroup::Today,
        1 => DateGroup::Yesterday,
        2..=6 => DateGroup::EarlierThisWeek,
        7..=28 => DateGroup::PreviousWeeks,
        _ => DateGroup::Older,
    }
}

pub fn group_order() -> [DateGroup; 5] {
    [
        DateGroup::Today,
        DateGroup::Yesterday,
        DateGroup::EarlierThisWeek,
        DateGroup::PreviousWeeks,
        DateGroup::Older,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Days;

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-30T12:00:00Z").unwrap().with_timezone(&Utc)
    }

    #[test]
    fn groups_by_age() {
        assert_eq!(group_for(now(), now()), DateGroup::Today);
        assert_eq!(group_for(now() - Days::new(1), now()), DateGroup::Yesterday);
        assert_eq!(group_for(now() - Days::new(3), now()), DateGroup::EarlierThisWeek);
        assert_eq!(group_for(now() - Days::new(14), now()), DateGroup::PreviousWeeks);
        assert_eq!(group_for(now() - Days::new(60), now()), DateGroup::Older);
    }

    #[test]
    fn future_notes_are_today() {
        assert_eq!(group_for(now() + Days::new(1), now()), DateGroup::Today);
    }
}
