//! The state at a glance, for the tray icon, its tooltip and the first menu line
//! (`docs/KONZEPT.md` 4). Texts are made by the shell, which knows the language.

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveTime, TimeZone, Utc};

use crate::model::{Item, State};
use crate::store::Store;

/// What the user is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Nothing in focus.
    Idle,
    /// Focus items, but none active ("Bereit", e.g. after finishing one).
    Ready,
    /// A task is active: the icon shows a dot.
    Working,
    /// Coffee break: the icon shows a cup.
    Break,
}

/// The state at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overview<'a> {
    pub mode: Mode,
    /// Number of focus items that do not wait: the number on the icon. It informs, it is no goal (D58).
    pub focus_count: usize,
    /// Focus items marked as waiting; the tooltip names them.
    pub waiting_count: usize,
    /// #1 of the focus list (active or ready).
    pub current: Option<&'a Item>,
    /// #2 of the focus list: "Danach".
    pub next: Option<&'a Item>,
    /// Checked and total checklist entries of `current`, if it has a checklist.
    pub progress: Option<(usize, usize)>,
}

/// The start of the calendar day of `now` in local time, as a point in time. A day that has no
/// midnight (a clock change at 00:00) starts at the first moment that exists.
pub fn day_start(now: DateTime<Local>) -> DateTime<Utc> {
    start_of(now.date_naive(), &Local)
}

/// The start of `day` in the time zone `tz`, see [`day_start`].
pub(crate) fn start_of<Tz: TimeZone>(day: NaiveDate, tz: &Tz) -> DateTime<Utc> {
    let midnight = day.and_time(NaiveTime::MIN);
    // Clock changes skip whole quarters of an hour, usually one hour.
    (0..=12)
        .find_map(|n| {
            tz.from_local_datetime(&(midnight + Duration::minutes(15 * n)))
                .earliest()
        })
        .map_or_else(|| midnight.and_utc(), |at| at.with_timezone(&Utc))
}

impl Store {
    /// How many items were finished since `start`, e.g. [`day_start`]. It confirms, it does not
    /// evaluate (D55, D57): no goal, no comparison, no series. Undo counts back by itself, since
    /// only items that are `done` now are counted.
    pub fn done_since(&self, start: DateTime<Utc>) -> usize {
        self.items()
            .iter()
            .filter(|it| it.state == State::Done && it.done_at.is_some_and(|at| at >= start))
            .count()
    }

    /// How many items were finished today (local calendar day).
    pub fn done_today(&self, now: DateTime<Local>) -> usize {
        self.done_since(day_start(now))
    }

    /// The state at a glance.
    pub fn overview(&self) -> Overview<'_> {
        let focus = self.list(State::Focus);
        let current = focus.first().copied();
        let mode = match current {
            None => Mode::Idle,
            Some(it) if it.active && self.on_break() => Mode::Break,
            Some(it) if it.active => Mode::Working,
            Some(_) => Mode::Ready,
        };
        let progress = current.filter(|it| !it.checklist.is_empty()).map(|it| {
            let done = it.checklist.iter().filter(|c| c.done).count();
            (done, it.checklist.len())
        });
        Overview {
            mode,
            focus_count: focus.iter().filter(|it| it.waiting_since.is_none()).count(),
            waiting_count: focus.iter().filter(|it| it.waiting_since.is_some()).count(),
            current,
            next: focus
                .iter()
                .skip(1)
                .find(|it| it.waiting_since.is_none())
                .copied(),
            progress,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NewItem, Target};
    use chrono::Utc;

    fn add(s: &mut Store, title: &str, target: Target, steps: usize) -> crate::Id {
        let mut new = NewItem::new(title);
        new.checklist = (0..steps).map(|i| format!("Schritt {i}")).collect();
        let id = new.id;
        s.add(new, target, Utc::now()).unwrap();
        id
    }

    #[test]
    fn modes_and_numbers() {
        let mut s = Store::new();
        assert_eq!(s.overview().mode, Mode::Idle);
        assert_eq!(s.overview().focus_count, 0);

        let a = add(&mut s, "a", Target::Now, 3);
        add(&mut s, "b", Target::Focus, 0);
        add(&mut s, "z", Target::Idea, 0);
        let o = s.overview();
        assert_eq!(o.mode, Mode::Working);
        assert_eq!(o.focus_count, 2);
        assert_eq!(o.current.map(|it| it.title.as_str()), Some("a"));
        assert_eq!(o.next.map(|it| it.title.as_str()), Some("b"));
        assert_eq!(o.progress, Some((0, 3)));

        s.pause().unwrap();
        assert_eq!(s.overview().mode, Mode::Break);

        s.finish(a, Utc::now()).unwrap();
        let o = s.overview();
        assert_eq!(o.mode, Mode::Ready);
        assert_eq!(o.current.map(|it| it.title.as_str()), Some("b"));
        assert_eq!(o.next, None);
        assert_eq!(o.progress, None);
    }

    #[test]
    fn waiting_tasks_do_not_count_and_are_not_next() {
        let mut s = Store::new();
        add(&mut s, "a", Target::Now, 0);
        let b = add(&mut s, "b", Target::Focus, 0);
        add(&mut s, "c", Target::Focus, 0);
        s.set_waiting(b, true, Utc::now()).unwrap();
        let o = s.overview();
        assert_eq!((o.focus_count, o.waiting_count), (2, 1));
        assert_eq!(o.next.map(|it| it.title.as_str()), Some("c"));
    }

    /// Covers days without a midnight when run in a zone that has them, e.g. `TZ=America/Havana`.
    #[test]
    fn every_day_starts_on_itself_early() {
        use chrono::{NaiveDate, Timelike};
        let first = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        for day in first.iter_days().take(730) {
            let noon = Local
                .from_local_datetime(&day.and_hms_opt(12, 0, 0).unwrap())
                .earliest()
                .unwrap();
            let start = day_start(noon).with_timezone(&Local);
            assert_eq!(start.date_naive(), day);
            assert!(start.hour() <= 1, "{start}");
        }
    }

    #[test]
    fn done_today_counts_the_local_day_and_counts_back_on_undo() {
        let now = Local::now();
        let start = day_start(now);
        assert!(start <= now.with_timezone(&Utc));
        assert!(now.with_timezone(&Utc) - start < Duration::hours(25));
        let mut s = Store::new();
        let (a, b, c) = (
            add(&mut s, "a", Target::Focus, 0),
            add(&mut s, "b", Target::Focus, 0),
            add(&mut s, "c", Target::Idea, 0),
        );
        assert_eq!(s.done_today(now), 0);
        s.finish(a, start + Duration::minutes(1)).unwrap();
        s.finish(b, start - Duration::minutes(1)).unwrap(); // yesterday
        assert_eq!(s.done_today(now), 1);
        s.finish(c, start + Duration::minutes(2)).unwrap();
        assert_eq!(s.done_since(start), 2);
        // Back to focus: no longer counted.
        s.send_to(a, crate::List::Focus, start + Duration::minutes(3))
            .unwrap();
        assert_eq!(s.done_since(start), 1);
    }
}
