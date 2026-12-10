//! Quick-entry parser (`docs/KONZEPT.md` 3.1): shortcuts typed into the input field.
//!
//! | typed | meaning |
//! |---|---|
//! | `@Name` | delegate to Name (the first one counts) |
//! | `!heute`, `!morgen`, `!übermorgen`, `!fr`, `!freitag`, `!28.11.`, `!28.11.2026`, `!2026-11-28` | note a date (the first one counts); English `!today`, `!tomorrow`, `!fri` work too |
//! | a link, path or mail target | becomes a resource and leaves the title |
//! | `NMS-19470` of a learned Jira project | becomes a resource and stays in the title (D26) |
//!
//! A word that only looks like a shortcut (`!wichtig`, `!31.02.`) stays in the title. A link
//! alone gives an item titled with its smart label (`PR #42`).

use chrono::{Datelike, Duration, NaiveDate};

use serde::Serialize;

use crate::jira::JiraProjects;
use crate::model::{NewItem, NewResource, ResourceType, Target};
use crate::resources::{classify, smart_label};

/// What the quick entry recognised.
/// A line of the description below the title. One that starts with `- ` or `* ` is a step: a
/// checklist item for a task, a bullet of the note for an idea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BodyLine {
    pub text: String,
    pub step: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct QuickEntry {
    pub title: String,
    pub date: Option<NaiveDate>,
    /// Person from `@Name`, without the `@`.
    pub delegate_to: Option<String>,
    pub resources: Vec<NewResource>,
    /// The lines below the first one: the description (D46).
    pub body: Vec<BodyLine>,
}

impl QuickEntry {
    /// Nothing to save.
    pub fn is_empty(&self) -> bool {
        self.title.is_empty() && self.resources.is_empty() && self.body.is_empty()
    }

    /// Where the entry goes when saved with the key for `chosen`: with `@Name` always to
    /// "Delegiert", else to `chosen`.
    pub fn target(&self, chosen: Target) -> Target {
        match &self.delegate_to {
            Some(name) => Target::Delegated(name.clone()),
            None => chosen,
        }
    }

    /// The new item for [`crate::Store::add`].
    pub fn into_new_item(self, target: &Target) -> NewItem {
        let idea = *target == Target::Idea;
        let mut item = NewItem::new(self.title);
        item.date = self.date;
        item.resources = self.resources;
        let mut note: Vec<String> = Vec::new();
        for line in self.body {
            match (line.step, idea) {
                (true, false) => item.checklist.push(line.text),
                (true, true) => note.push(format!("- {}", line.text)),
                (false, _) => note.push(line.text),
            }
        }
        item.note = note.join("\n").trim_matches('\n').to_string();
        item
    }
}

/// Parse the text of the quick entry. `today` resolves relative dates.
pub fn parse(input: &str, today: NaiveDate) -> QuickEntry {
    parse_with(input, today, &JiraProjects::default())
}

/// Parse with the learned Jira projects: a bare key of a known project becomes a resource and
/// stays in the title. Jira links in the same input count as learned already.
pub fn parse_with(input: &str, today: NaiveDate, jira: &JiraProjects) -> QuickEntry {
    parse_inner(input, today, jira, true)
}

/// Parse on a device that does not delegate (the phone, Tasqlet-Android A12): `@Name` is no
/// shortcut there and stays in the title, so nothing captured vanishes into "Delegiert".
pub fn parse_undelegated(input: &str, today: NaiveDate) -> QuickEntry {
    parse_inner(input, today, &JiraProjects::default(), false)
}

fn parse_inner(input: &str, today: NaiveDate, jira: &JiraProjects, delegate: bool) -> QuickEntry {
    let (input, rest) = input.split_once('\n').unwrap_or((input, ""));
    let all_words = || input.split_whitespace().chain(rest.split_whitespace());
    let mut jira = jira.clone();
    for word in all_words() {
        jira.learn(trim_punctuation(word));
    }
    let mut entry = QuickEntry::default();
    let mut words: Vec<&str> = Vec::new();
    // Resources in the order they appear, so Alt+1 is usually the ticket; `true` marks one made
    // from a bare Jira key.
    let mut found: Vec<(NewResource, bool)> = Vec::new();
    for word in input.split_whitespace() {
        if let Some(rest) = word.strip_prefix('@')
            && delegate
        {
            let name = person(rest);
            if entry.delegate_to.is_none() && !name.is_empty() {
                entry.delegate_to = Some(name.to_string());
                continue;
            }
        } else if let Some(rest) = word.strip_prefix('!') {
            if entry.date.is_none()
                && let Some(date) = date(rest.trim_end_matches([',', ';']), today)
            {
                entry.date = Some(date);
                continue;
            }
        } else {
            let core = trim_punctuation(word);
            if let Some(kind) = classify(core) {
                let resource = NewResource {
                    kind,
                    target: core.to_string(),
                    label: None,
                };
                found.push((resource, false));
                continue;
            }
            if let Some(link) = jira.link(core)
                && !found.iter().any(|(r, _)| r.target == link)
            {
                let resource = NewResource {
                    kind: ResourceType::Url,
                    target: link,
                    label: None,
                };
                found.push((resource, true));
            }
        }
        words.push(word);
    }
    // A key whose link was typed as well needs no second chip; the typed link wins.
    let typed: Vec<String> = found
        .iter()
        .filter(|(_, from_key)| !from_key)
        .map(|(r, _)| smart_label(&r.target))
        .collect();
    entry.resources = found
        .into_iter()
        .filter(|(r, from_key)| !from_key || !typed.contains(&smart_label(&r.target)))
        .map(|(r, _)| r)
        .collect();
    entry.title = words.join(" ");
    if entry.title.is_empty()
        && rest.trim().is_empty()
        && let Some(first) = entry.resources.first()
    {
        entry.title = smart_label(&first.target);
    }
    entry.body = body(rest, &mut entry.resources);
    entry
}

/// The description: every line below the first. `@Name` and `!Datum` count only in the title line;
/// links, paths and mails become resources in every line and leave the text. Blank lines at the
/// start and the end are dropped.
fn body(rest: &str, resources: &mut Vec<NewResource>) -> Vec<BodyLine> {
    let mut lines = Vec::new();
    for line in rest.lines() {
        let trimmed = line.trim_start();
        let (step, text) = match trimmed.strip_prefix(['-', '*']) {
            Some(r) if r.starts_with(char::is_whitespace) && !r.trim().is_empty() => {
                (true, r.trim())
            }
            _ => (false, line.trim_end()),
        };
        let mut found = false;
        let kept: Vec<&str> = text
            .split_whitespace()
            .filter(|word| {
                let core = trim_punctuation(word);
                let Some(kind) = classify(core) else {
                    return true;
                };
                found = true;
                if !resources.iter().any(|r| r.target == core) {
                    resources.push(NewResource {
                        kind,
                        target: core.to_string(),
                        label: None,
                    });
                }
                false
            })
            .collect();
        let text = if found {
            kept.join(" ")
        } else {
            text.to_string()
        };
        if found && text.is_empty() {
            continue;
        }
        lines.push(BodyLine { text, step });
    }
    while lines.first().is_some_and(|l| l.text.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.text.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// A word without surrounding punctuation: `(https://x.de/a).` → `https://x.de/a`.
fn trim_punctuation(word: &str) -> &str {
    word.trim_start_matches(['<', '(', '"'])
        .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '>', '"'])
}

/// The name in `@Name,`: letters, digits, `.`, `_`, `-`, without trailing punctuation.
fn person(rest: &str) -> &str {
    let end = rest
        .char_indices()
        .find(|(_, c)| !(c.is_alphanumeric() || matches!(c, '.' | '_' | '-')))
        .map_or(rest.len(), |(i, _)| i);
    rest[..end].trim_end_matches(['.', '_', '-'])
}

const WEEKDAYS: [[&str; 2]; 7] = [
    ["montag", "monday"],
    ["dienstag", "tuesday"],
    ["mittwoch", "wednesday"],
    ["donnerstag", "thursday"],
    ["freitag", "friday"],
    ["samstag", "saturday"],
    ["sonntag", "sunday"],
];

/// A date from the text after `!`.
pub fn date(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    let w = word.to_lowercase();
    let days = |n: i64| today.checked_add_signed(Duration::days(n));
    match w.as_str() {
        "heute" | "today" => return Some(today),
        "morgen" | "tomorrow" => return days(1),
        "übermorgen" | "uebermorgen" => return days(2),
        _ => {}
    }
    if w.chars().count() >= 2 && w.chars().all(char::is_alphabetic) {
        let weekday = WEEKDAYS
            .iter()
            .position(|names| names.iter().any(|n| n.starts_with(&w)))?;
        let today_index = today.weekday().num_days_from_monday() as i64;
        return days((weekday as i64 - today_index).rem_euclid(7));
    }
    if let Ok(iso) = NaiveDate::parse_from_str(&w, "%Y-%m-%d") {
        return Some(iso);
    }
    numeric_date(&w, today)
}

/// `28.11.`, `28.11`, `28.11.26`, `28.11.2026`. Without a year the next such day from today on.
fn numeric_date(w: &str, today: NaiveDate) -> Option<NaiveDate> {
    let parts: Vec<&str> = w.split('.').collect();
    let (d, m, y) = match parts.as_slice() {
        [d, m] | [d, m, ""] => (*d, *m, None),
        [d, m, y] if !y.is_empty() => (*d, *m, Some(*y)),
        _ => return None,
    };
    let number = |s: &str, max_len: usize| -> Option<u32> {
        (!s.is_empty() && s.len() <= max_len && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let (day, month) = (number(d, 2)?, number(m, 2)?);
    match y {
        Some(y) => {
            let year = number(y, 4).filter(|_| y.len() == 2 || y.len() == 4)? as i32;
            let year = if year < 100 { year + 2000 } else { year };
            NaiveDate::from_ymd_opt(year, month, day)
        }
        None => (today.year()..=today.year() + 4)
            .filter_map(|year| NaiveDate::from_ymd_opt(year, month, day))
            .find(|date| *date >= today),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ResourceType;

    #[test]
    fn without_delegation_a_name_stays_in_the_title() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let e = parse_undelegated("Vertrag @Ben schicken !morgen https://example.org", today);
        assert_eq!(e.title, "Vertrag @Ben schicken");
        assert_eq!(e.delegate_to, None);
        assert_eq!(e.target(Target::Focus), Target::Focus);
        assert_eq!(e.date, NaiveDate::from_ymd_opt(2026, 12, 11));
        assert_eq!(e.resources.len(), 1);
    }

    /// Tuesday, 24 November 2026.
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 24).unwrap()
    }

    fn d(month: u32, day: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2026, month, day)
    }

    #[test]
    fn dates() {
        let next_year = NaiveDate::from_ymd_opt(2027, 1, 3);
        let cases: &[(&str, Option<NaiveDate>)] = &[
            ("heute", d(11, 24)),
            ("Heute", d(11, 24)),
            ("today", d(11, 24)),
            ("morgen", d(11, 25)),
            ("übermorgen", d(11, 26)),
            ("di", d(11, 24)),
            ("mi", d(11, 25)),
            ("fr", d(11, 27)),
            ("freitag", d(11, 27)),
            ("fri", d(11, 27)),
            ("mo", d(11, 30)),
            ("montag", d(11, 30)),
            ("so", d(11, 29)),
            ("su", d(11, 29)),
            ("28.11.", d(11, 28)),
            ("28.11", d(11, 28)),
            ("1.12.", d(12, 1)),
            ("3.1.", next_year),
            ("24.11.", d(11, 24)),
            ("28.11.2026", d(11, 28)),
            ("28.11.27", NaiveDate::from_ymd_opt(2027, 11, 28)),
            ("2026-12-24", d(12, 24)),
            ("29.02.", NaiveDate::from_ymd_opt(2028, 2, 29)),
            ("31.02.", None),
            ("wichtig", None),
            ("f", None),
            ("moin", None),
            ("1", None),
            ("1.2.3", None),
            ("12.13.", None),
        ];
        for (word, expected) in cases {
            assert_eq!(date(word, today()), *expected, "!{word}");
        }
    }

    fn url(target: &str) -> NewResource {
        NewResource {
            kind: classify(target).unwrap(),
            target: target.into(),
            label: None,
        }
    }

    #[test]
    fn examples_from_the_concept() {
        let cases: Vec<(&str, QuickEntry)> = vec![
            (
                "Release-Notes 3.4 schreiben",
                QuickEntry {
                    title: "Release-Notes 3.4 schreiben".into(),
                    ..Default::default()
                },
            ),
            (
                "Load-Test-Umgebung aufsetzen @Jonas",
                QuickEntry {
                    title: "Load-Test-Umgebung aufsetzen".into(),
                    delegate_to: Some("Jonas".into()),
                    ..Default::default()
                },
            ),
            (
                "Angebot prüfen !fr",
                QuickEntry {
                    title: "Angebot prüfen".into(),
                    date: d(11, 27),
                    ..Default::default()
                },
            ),
            (
                "Rechnung Q3 klären !28.11. @Buchhaltung",
                QuickEntry {
                    title: "Rechnung Q3 klären".into(),
                    date: d(11, 28),
                    delegate_to: Some("Buchhaltung".into()),
                    ..Default::default()
                },
            ),
            (
                "Review https://github.com/example/core/pull/42 !heute",
                QuickEntry {
                    title: "Review".into(),
                    date: d(11, 24),
                    resources: vec![url("https://github.com/example/core/pull/42")],
                    ..Default::default()
                },
            ),
            (
                "https://github.com/example/core/pull/42",
                QuickEntry {
                    title: "PR #42".into(),
                    resources: vec![url("https://github.com/example/core/pull/42")],
                    ..Default::default()
                },
            ),
            (
                "Spec lesen ~/projekte/core/docs/spec.md und https://jira.example.com/browse/CORE-418",
                QuickEntry {
                    title: "Spec lesen und".into(),
                    resources: vec![
                        url("~/projekte/core/docs/spec.md"),
                        url("https://jira.example.com/browse/CORE-418"),
                    ],
                    ..Default::default()
                },
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(parse(input, today()), expected, "{input}");
        }
    }

    #[test]
    fn words_that_only_look_like_shortcuts_stay() {
        let e = parse("Hilfe! Was ist !wichtig an @ und a@b.de?", today());
        assert_eq!(e.title, "Hilfe! Was ist !wichtig an @ und a@b.de?");
        assert_eq!(
            e,
            QuickEntry {
                title: e.title.clone(),
                ..Default::default()
            }
        );
    }

    #[test]
    fn first_person_and_date_count_the_rest_stays() {
        let e = parse("Abstimmen mit @Frank und @Jonas !mo !fr", today());
        assert_eq!(e.delegate_to.as_deref(), Some("Frank"));
        assert_eq!(e.date, d(11, 30));
        assert_eq!(e.title, "Abstimmen mit und @Jonas !fr");
    }

    #[test]
    fn punctuation_around_shortcuts() {
        let e = parse("Frag @Jonas, siehe (https://x.example.com/a).", today());
        assert_eq!(e.delegate_to.as_deref(), Some("Jonas"));
        assert_eq!(e.title, "Frag siehe");
        assert_eq!(e.resources[0].target, "https://x.example.com/a");
        assert_eq!(
            parse("an @frank.mueller.", today()).delegate_to.as_deref(),
            Some("frank.mueller")
        );
    }

    #[test]
    fn mail_and_file_targets() {
        let e = parse("~/Mail/rechnung-0931.eml", today());
        assert_eq!(e.title, "Mail: rechnung-0931");
        assert_eq!(e.resources[0].kind, ResourceType::Mail);
        let e = parse("Logs ansehen /var/log/nginx/", today());
        assert_eq!(e.title, "Logs ansehen");
        assert_eq!(e.resources[0].kind, ResourceType::File);
    }

    #[test]
    fn target_follows_the_person() {
        let e = parse("x @Jonas", today());
        assert_eq!(e.target(Target::Now), Target::Delegated("Jonas".into()));
        assert_eq!(parse("x", today()).target(Target::Focus), Target::Focus);
        assert!(parse("   ", today()).is_empty());
        assert!(
            parse("@Jonas", today()).is_empty(),
            "a person alone is nothing to save"
        );
    }

    fn jira() -> JiraProjects {
        let mut jira = JiraProjects::default();
        jira.learn("https://jira.firma.de/browse/NMS-19465");
        jira
    }

    #[test]
    fn learned_jira_keys_become_resources_and_stay_in_the_title() {
        let e = parse_with(
            "NMS-19470: Review Outgoing-Timestamps UTC",
            today(),
            &jira(),
        );
        assert_eq!(e.title, "NMS-19470: Review Outgoing-Timestamps UTC");
        assert_eq!(
            e.resources,
            vec![url("https://jira.firma.de/browse/NMS-19470")]
        );
    }

    #[test]
    fn unknown_projects_and_lookalikes_stay_text() {
        let e = parse_with("CORE-1 auf UTF-8 und SHA-256 prüfen", today(), &jira());
        assert!(e.resources.is_empty());
        assert_eq!(e.title, "CORE-1 auf UTF-8 und SHA-256 prüfen");
    }

    #[test]
    fn a_link_in_the_same_input_teaches_its_project() {
        let e = parse_with(
            "Siehe https://jira.example.com/browse/CORE-418 und CORE-419",
            today(),
            &JiraProjects::default(),
        );
        assert_eq!(e.title, "Siehe und CORE-419");
        assert_eq!(
            e.resources,
            vec![
                url("https://jira.example.com/browse/CORE-418"),
                url("https://jira.example.com/browse/CORE-419"),
            ]
        );
    }

    #[test]
    fn key_and_its_link_give_one_chip() {
        let e = parse_with(
            "NMS-19470 https://jira.firma.de/browse/NMS-19470?focusedId=3",
            today(),
            &jira(),
        );
        assert_eq!(e.resources.len(), 1);
        assert_eq!(
            e.resources[0].target,
            "https://jira.firma.de/browse/NMS-19470?focusedId=3"
        );
        assert_eq!(e.title, "NMS-19470");
    }

    #[test]
    fn resources_keep_the_order_of_the_text() {
        let e = parse_with(
            "NMS-19470 prüfen https://github.com/example/core/pull/57",
            today(),
            &jira(),
        );
        let labels: Vec<String> = e.resources.iter().map(|r| smart_label(&r.target)).collect();
        assert_eq!(labels, ["NMS-19470", "PR #57"], "Alt+1 is the ticket");
    }

    #[test]
    fn into_new_item_carries_everything() {
        let item = parse(
            "Review https://github.com/example/core/pull/42 !fr",
            today(),
        )
        .into_new_item(&Target::Focus);
        assert_eq!(item.title, "Review");
        assert_eq!(item.date, d(11, 27));
        assert_eq!(item.resources.len(), 1);
    }

    #[test]
    fn further_lines_are_the_description_and_dashes_are_steps() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let e = parse(
            "Release vorbereiten !fr\nmit @Jonas besprochen\n- Changelog https://example.com/cl\n* Tag setzen\n-kein Schritt\n",
            today,
        );
        assert_eq!(e.title, "Release vorbereiten");
        assert!(e.date.is_some());
        assert_eq!(e.delegate_to, None, "@Name counts only in the title line");
        assert_eq!(e.resources.len(), 1);
        let task = e.clone().into_new_item(&Target::Focus);
        assert_eq!(task.checklist, ["Changelog", "Tag setzen"]);
        assert_eq!(task.note, "mit @Jonas besprochen\n-kein Schritt");
        let idea = e.into_new_item(&Target::Idea);
        assert!(idea.checklist.is_empty());
        assert_eq!(
            idea.note,
            "mit @Jonas besprochen\n- Changelog\n- Tag setzen\n-kein Schritt"
        );
    }

    #[test]
    fn a_link_alone_in_the_title_line_still_names_the_entry() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let e = parse("https://github.com/o/r/pull/42", today);
        assert_eq!(e.title, "PR #42");
        assert!(e.body.is_empty());
        let e = parse("\n- erster Schritt", today);
        assert_eq!(e.title, "");
        assert!(!e.is_empty());
    }
}
