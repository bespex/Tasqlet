//! Clearing old finished items (D78): only by hand, only what is done, by the day it was finished.
//! Open tasks and ideas are never touched, however old they are.

use chrono::{DateTime, Days, Months, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{Item, State};
use crate::overview::start_of;
use crate::store::Store;

/// How long ago an item has to be finished at least to be cleared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Age {
    Year,
    SixMonths,
    ThreeMonths,
    Month,
    Week,
}

impl Age {
    /// All of them, the longest first: the order the interfaces offer them in.
    pub const ALL: [Age; 5] = [
        Age::Year,
        Age::SixMonths,
        Age::ThreeMonths,
        Age::Month,
        Age::Week,
    ];

    /// Start of the first day that stays, in the time zone of `now`: with a week, on the 25th, what was
    /// finished on the 18th stays and what was finished on the 17th goes.
    pub fn cutoff<Tz: TimeZone>(self, now: DateTime<Tz>) -> DateTime<Utc> {
        let today = now.date_naive();
        let day = match self {
            Age::Year => today.checked_sub_months(Months::new(12)),
            Age::SixMonths => today.checked_sub_months(Months::new(6)),
            Age::ThreeMonths => today.checked_sub_months(Months::new(3)),
            Age::Month => today.checked_sub_months(Months::new(1)),
            Age::Week => today.checked_sub_days(Days::new(7)),
        }
        .unwrap_or(today);
        start_of(day, &now.timezone())
    }
}

/// Whether `item` was finished before `cutoff`. Without a date of finishing the last change counts, as
/// for the year of the archive.
pub(crate) fn finished_before(item: &Item, cutoff: DateTime<Utc>) -> bool {
    item.state == State::Done && item.done_at.unwrap_or(item.updated_at) < cutoff
}

/// How many items [`Action::ClearDone`](crate::Action::ClearDone) with this `cutoff` would delete.
pub fn count(store: &Store, cutoff: DateTime<Utc>) -> usize {
    store
        .items()
        .iter()
        .filter(|it| finished_before(it, cutoff))
        .count()
}

/// [`count`] for every age, in the order of [`Age::ALL`].
pub fn counts<Tz: TimeZone>(store: &Store, now: DateTime<Tz>) -> Vec<(Age, usize)> {
    Age::ALL
        .into_iter()
        .map(|age| (age, count(store, age.cutoff(now.clone()))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Error, Id, NewItem, Session, Target};
    use chrono::FixedOffset;

    fn at(text: &str) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(text).unwrap()
    }

    #[test]
    fn the_cutoff_is_the_start_of_a_local_day() {
        let now = at("2026-12-25T14:30:00+01:00");
        let cut = |age: Age| age.cutoff(now).to_rfc3339();
        assert_eq!(cut(Age::Week), "2026-12-17T23:00:00+00:00");
        assert_eq!(cut(Age::Month), "2026-11-24T23:00:00+00:00");
        assert_eq!(cut(Age::ThreeMonths), "2026-09-24T23:00:00+00:00");
        assert_eq!(cut(Age::SixMonths), "2026-06-24T23:00:00+00:00");
        assert_eq!(cut(Age::Year), "2025-12-24T23:00:00+00:00");
        // The 31st a month back: the last day of the shorter month.
        assert_eq!(
            Age::Month
                .cutoff(at("2026-03-31T08:00:00+00:00"))
                .to_rfc3339(),
            "2026-02-28T00:00:00+00:00"
        );
    }

    #[test]
    fn only_old_finished_items_go_and_undo_brings_all_back_at_once() {
        let mut store = Store::new();
        let old = at("2020-01-01T10:00:00+00:00").to_utc();
        let mut add = |title: &str, target: Target, done: Option<&str>| -> Id {
            let new = NewItem::new(title);
            let id = new.id;
            store.add(new, target, old).unwrap();
            if let Some(done) = done {
                store.apply(Action::Finish(id), at(done).to_utc()).unwrap();
            }
            id
        };
        let task = add("old open task", Target::Focus, None);
        let idea = add("old idea", Target::Idea, None);
        let gone = [
            add("a", Target::Focus, Some("2025-03-01T10:00:00+00:00")),
            add("b", Target::Focus, Some("2026-12-17T23:59:59+00:00")),
        ];
        let kept = add("c", Target::Focus, Some("2026-12-18T00:00:00+00:00"));

        let now = at("2026-12-25T14:30:00+00:00");
        let before = Age::Week.cutoff(now);
        assert_eq!(count(&store, before), 2);
        assert_eq!(
            counts(&store, now),
            [
                (Age::Year, 1),
                (Age::SixMonths, 1),
                (Age::ThreeMonths, 1),
                (Age::Month, 1),
                (Age::Week, 2),
            ]
        );

        let all = store.clone();
        let mut session = Session::new(store);
        session
            .apply(Action::ClearDone { before }, now.to_utc())
            .unwrap();
        let left = session.store();
        assert!(gone.iter().all(|id| left.get(*id).is_none()));
        assert!([task, idea, kept].iter().all(|id| left.get(*id).is_some()));
        left.check_invariants().unwrap();
        assert_eq!(
            session.apply(Action::ClearDone { before }, now.to_utc()),
            Err(Error::Unchanged)
        );
        session.undo().unwrap();
        assert_eq!(*session.store(), all);
    }
}
