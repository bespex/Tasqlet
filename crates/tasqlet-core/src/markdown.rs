//! Markdown in Tasqlet (`docs/INHALT.md`): what the description and the list of an entry mean to the code.
//!
//! The description (`note`) is Markdown the code never interprets, except to read a title and a preview from
//! it ([`plain`], [`title_from_note`]). The list is flat and has two faces: a checklist for a task, bullets for
//! an idea. Both are stored the same way (`checklist`); [`parse_list`] reads either face from text and
//! [`list_to_text`] writes it, [`match_checklist`] keeps ids and ticks when the text is saved.

use serde::Serialize;

use crate::model::{ChecklistItem, Id, Item, State};

/// One line of a list as text: its words and whether it is ticked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListLine {
    pub text: String,
    pub done: bool,
}

/// The face of the list: boxes and ticks for a task, bullets for an idea (`docs/INHALT.md` 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Task,
    Idea,
}

impl ListKind {
    /// The face an item shows: bullets for an idea, a checklist for everything else.
    pub fn of(item: &Item) -> Self {
        if item.state == State::Idea {
            ListKind::Idea
        } else {
            ListKind::Task
        }
    }
}

/// Read a list from text, line by line (`docs/INHALT.md` 3.2). The same for both kinds.
///
/// A bullet (`-`, `*`, `+`, `•`) or a number (`1.`, `1)`) and a box (`[]`, `[ ]`, `[x]`) are optional and may
/// come together (`- [x] Text`). Boxes pasted from a mail or chat count as well (`☐`, `□` open; `☑`, `☒`, `✓`,
/// `✔` ticked). Indentation is ignored: there is one level. A line without any mark is a
/// step as well; empty lines are skipped.
pub fn parse_list(text: &str) -> Vec<ListLine> {
    text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<ListLine> {
    let mut rest = strip_marker(line.trim());
    let mut done = false;
    if let Some((ticked, after)) = strip_box(rest) {
        done = ticked;
        rest = after;
    } else if let Some(after) = rest.strip_prefix(['☐', '□']) {
        rest = after;
    } else if let Some(after) = rest.strip_prefix(['☑', '☒', '✓', '✔']) {
        done = true;
        rest = after;
    }
    let text = rest.trim();
    (!text.is_empty()).then(|| ListLine {
        text: text.to_string(),
        done,
    })
}

/// The line without a leading bullet or number; a mark glued to the word (`-x`, `**b**`, `1.5`) is no mark.
fn strip_marker(line: &str) -> &str {
    let mut chars = line.chars();
    match chars.next() {
        Some('-' | '*' | '+' | '•') => {
            let rest = chars.as_str();
            if rest.is_empty() {
                return rest;
            }
            if rest.starts_with(char::is_whitespace) {
                return rest.trim_start();
            }
            line
        }
        Some(c) if c.is_ascii_digit() => {
            let digits = line.chars().take_while(char::is_ascii_digit).count();
            let rest = &line[digits..];
            match rest.strip_prefix(['.', ')']) {
                Some(after) if after.is_empty() => after,
                Some(after) if after.starts_with(char::is_whitespace) => after.trim_start(),
                _ => line,
            }
        }
        _ => line,
    }
}

/// A leading `[]`, `[ ]`, `[x]` or `[X]`, when followed by a space or the end: (ticked, rest).
fn strip_box(line: &str) -> Option<(bool, &str)> {
    let (ticked, after) = if let Some(a) = line.strip_prefix("[]") {
        (false, a)
    } else if let Some(a) = line.strip_prefix("[ ]") {
        (false, a)
    } else {
        let a = line
            .strip_prefix("[x]")
            .or_else(|| line.strip_prefix("[X]"))?;
        (true, a)
    };
    (after.is_empty() || after.starts_with(char::is_whitespace)).then_some((ticked, after))
}

/// The list as it stands in the editor: `[] Text` and `[x] Text` for a task, `- Text` for an idea (a ticked
/// point `- [x] Text`).
pub fn list_to_text(items: &[ChecklistItem], kind: ListKind) -> String {
    render(items, kind, false)
}

/// The list as GitHub Markdown, for copying out: `- [ ] Text` and `- [x] Text` for a task, `- Text` for an idea.
pub fn list_to_github(items: &[ChecklistItem], kind: ListKind) -> String {
    render(items, kind, true)
}

fn render(items: &[ChecklistItem], kind: ListKind, github: bool) -> String {
    items
        .iter()
        .map(|c| match (kind, c.done) {
            (ListKind::Task, false) if github => format!("- [ ] {}", c.text),
            (ListKind::Task, false) => format!("[] {}", c.text),
            (ListKind::Task, true) if github => format!("- [x] {}", c.text),
            (ListKind::Task, true) => format!("[x] {}", c.text),
            (ListKind::Idea, false) => format!("- {}", c.text),
            (ListKind::Idea, true) => format!("- [x] {}", c.text),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Match the lines of an edited list to the steps it had, so that each step keeps its id (sync works per
/// step) and the list is the text in that order. `done` comes from the line.
///
/// A line takes over the step with the same text; else, one at the same place or elsewhere whose text is
/// similar (a rename); the rest are new steps. Steps no line took are gone.
pub fn match_checklist(existing: &[ChecklistItem], lines: &[ListLine]) -> Vec<ChecklistItem> {
    let mut taken: Vec<Option<usize>> = vec![None; lines.len()];
    let mut used = vec![false; existing.len()];
    // 1. The same text, in order, so that equal duplicates keep their sequence.
    for (n, line) in lines.iter().enumerate() {
        if let Some(e) = (0..existing.len()).find(|&e| !used[e] && existing[e].text == line.text) {
            used[e] = true;
            taken[n] = Some(e);
        }
    }
    // 2. The same place with a similar text, then the most similar text anywhere.
    for (n, line) in lines.iter().enumerate() {
        if taken[n].is_some() {
            continue;
        }
        if n < existing.len() && !used[n] && similarity(&existing[n].text, &line.text) >= 0.4 {
            used[n] = true;
            taken[n] = Some(n);
        }
    }
    for (n, line) in lines.iter().enumerate() {
        if taken[n].is_some() {
            continue;
        }
        let best = (0..existing.len())
            .filter(|&e| !used[e])
            .map(|e| (e, similarity(&existing[e].text, &line.text)))
            .filter(|&(_, s)| s >= 0.7)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((e, _)) = best {
            used[e] = true;
            taken[n] = Some(e);
        }
    }
    lines
        .iter()
        .zip(taken)
        .map(|(line, e)| ChecklistItem {
            id: e.map_or_else(Id::generate, |e| existing[e].id),
            text: line.text.clone(),
            done: line.done,
            // A matched step keeps what a newer version stored with it.
            extra: e.map_or_else(serde_json::Map::new, |e| existing[e].extra.clone()),
        })
        .collect()
}

/// How alike two texts are, 0 to 1: 0.8 if one stands inside the other, else the Dice coefficient of their
/// letter pairs, ignoring case.
fn similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    if a == b {
        return 1.0;
    }
    // Words added to a step or taken from it: the shorter text stands inside the longer one.
    let (short, long) = if a.len() <= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    if short.chars().count() >= 3 && long.contains(short.as_str()) {
        return 0.8;
    }
    let pairs = |s: &str| -> Vec<(char, char)> {
        let c: Vec<char> = s.chars().collect();
        c.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let (pa, mut pb) = (pairs(&a), pairs(&b));
    if pa.is_empty() || pb.is_empty() {
        return 0.0;
    }
    let total = pa.len() + pb.len();
    let mut hits = 0;
    for p in &pa {
        if let Some(i) = pb.iter().position(|q| q == p) {
            pb.swap_remove(i);
            hits += 1;
        }
    }
    2.0 * hits as f64 / total as f64
}

/// A line of Markdown as plain text: no heading, quote, list or box mark in front, no emphasis, code ticks or
/// link syntax (a link keeps its words). A rule or a code fence gives an empty text.
pub fn plain(line: &str) -> String {
    let mut s = line.trim();
    if s.starts_with("```") || s.starts_with("~~~") {
        return String::new();
    }
    if s.len() >= 3
        && s.chars().all(|c| matches!(c, '-' | '*' | '_' | ' '))
        && s.contains(['-', '*', '_'])
    {
        let marks = s.chars().filter(|c| *c != ' ').count();
        if marks >= 3
            && s.chars()
                .filter(|c| *c != ' ')
                .all(|c| c == s.chars().next().unwrap_or(' '))
        {
            return String::new();
        }
    }
    loop {
        let before = s;
        s = s.trim_start_matches('#').trim_start();
        if let Some(r) = s.strip_prefix('>') {
            s = r.trim_start();
        }
        s = strip_marker(s);
        if let Some((_, after)) = strip_box(s) {
            s = after.trim_start();
        }
        if s == before {
            break;
        }
    }
    strip_inline(s).trim().to_string()
}

/// Remove inline Markdown: `**bold**`, `__bold__`, `*it*`, `_it_`, `~~gone~~`, `` `code` ``, `[text](url)`,
/// `![alt](url)`. A `_` or `*` inside a word (`snake_case`, `2*3`) stays.
fn strip_inline(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let prev_word = i > 0 && chars[i - 1].is_alphanumeric();
        let next_word = chars.get(i + 1).is_some_and(|c| c.is_alphanumeric());
        match c {
            '!' if chars.get(i + 1) == Some(&'[') => {}
            '[' => {
                if let Some(close) = chars[i..].iter().position(|&c| c == ']').map(|p| i + p)
                    && chars.get(close + 1) == Some(&'(')
                    && let Some(end) = chars[close..]
                        .iter()
                        .position(|&c| c == ')')
                        .map(|p| close + p)
                {
                    out.extend(&chars[i + 1..close]);
                    i = end;
                } else {
                    out.push(c);
                }
            }
            '`' | '~' => {}
            '*' | '_' if !(prev_word && next_word) => {}
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

/// The title of an entry without one: its first line with some text, as plain text (`docs/INHALT.md` 4.9).
///
/// Returns an empty string for an empty description; the interface shows its own placeholder then.
pub fn title_from_note(note: &str) -> String {
    note.lines()
        .map(plain)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}

/// The title for an entry without one: from the description, else from the first point of its list.
pub fn title_from_content<'a>(note: &str, mut steps: impl Iterator<Item = &'a str>) -> String {
    let title = title_from_note(note);
    if title.is_empty() {
        steps
            .find_map(|s| Some(plain(s)).filter(|t| !t.is_empty()))
            .unwrap_or_default()
    } else {
        title
    }
}

/// One line of the preview under a title in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviewLine {
    pub text: String,
    /// Shown with a point: a point of the list, or a bullet of the description.
    pub point: bool,
}

/// At most `max` lines to preview an entry (`docs/INHALT.md` 4.11): first the open points of the list, then
/// the description without Markdown; empty lines do not count. A description line that is the title of an
/// entry without one is left out.
pub fn preview_lines(item: &Item, max: usize) -> Vec<PreviewLine> {
    let mut lines: Vec<PreviewLine> = item
        .checklist
        .iter()
        .filter(|c| !c.done)
        .map(|c| PreviewLine {
            text: plain(&c.text),
            point: true,
        })
        .collect();
    let mut skip_title = item.title.trim().is_empty();
    for raw in item.note.lines() {
        let text = plain(raw);
        if text.is_empty() {
            continue;
        }
        if skip_title {
            skip_title = false;
            continue;
        }
        let point = strip_marker(raw.trim()) != raw.trim();
        lines.push(PreviewLine { text, point });
    }
    lines.truncate(max);
    lines
}

/// What Enter does after `left`, the part of a line of the description before the cursor (INHALT 3.3, 3.4):
/// a point goes on in its level and kind (a number counts up, a box stays a box, a quote stays a quote); on an
/// empty point the list ends there, or goes out one level. The same rule as `enter` in the desktop's editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListEnter {
    /// Not in a list: a plain new line.
    Plain,
    /// The new line starts with this.
    Continue(String),
    /// An empty point: the line is replaced by this (empty, or the point one level out) and no new line follows.
    End(String),
}

pub fn list_enter(left: &str) -> ListEnter {
    let indent_len = left.len() - left.trim_start_matches([' ', '\t']).len();
    let (indent, rest) = left.split_at(indent_len);
    if let Some(after) = rest.strip_prefix('>') {
        return if after.trim().is_empty() {
            ListEnter::End(String::new())
        } else {
            ListEnter::Continue(format!("{indent}> "))
        };
    }
    let Some((marker, after)) = list_marker(rest) else {
        return ListEnter::Plain;
    };
    let gap = after.len() - after.trim_start().len();
    if gap == 0 && !after.is_empty() {
        return ListEnter::Plain; // "-text" or "1.5" is no point
    }
    let after = after.trim_start();
    let (boxed, content) = match after
        .strip_prefix("[ ]")
        .or_else(|| after.strip_prefix("[x]"))
        .or_else(|| after.strip_prefix("[X]"))
    {
        Some(c) if c.is_empty() || c.starts_with(char::is_whitespace) => (true, c.trim()),
        _ => (false, after.trim()),
    };
    if content.is_empty() {
        return ListEnter::End(if indent.len() >= 2 {
            format!(
                "{}{} {}",
                &indent[2..],
                marker,
                if boxed { "[ ] " } else { "" }
            )
        } else {
            String::new()
        });
    }
    let next = match marker.strip_suffix(['.', ')']) {
        Some(n) => match n.parse::<u64>() {
            Ok(n) => format!("{}{}", n + 1, &marker[marker.len() - 1..]),
            Err(_) => marker.to_owned(),
        },
        None => marker.to_owned(),
    };
    ListEnter::Continue(format!(
        "{indent}{next} {}",
        if boxed { "[ ] " } else { "" }
    ))
}

/// The marker a point starts with (`-`, `*`, `+`, `1.`, `1)`) and what follows it.
fn list_marker(rest: &str) -> Option<(&str, &str)> {
    if let Some(c) = rest.chars().next().filter(|c| matches!(c, '-' | '*' | '+')) {
        return Some(rest.split_at(c.len_utf8()));
    }
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 || digits > 9 {
        return None;
    }
    let punct = rest[digits..]
        .chars()
        .next()
        .filter(|c| matches!(c, '.' | ')'))?;
    Some(rest.split_at(digits + punct.len_utf8()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(text: &str, done: bool) -> ChecklistItem {
        ChecklistItem {
            id: Id::generate(),
            text: text.into(),
            done,
            extra: serde_json::Map::new(),
        }
    }

    fn texts(lines: &[ListLine]) -> Vec<(&str, bool)> {
        lines.iter().map(|l| (l.text.as_str(), l.done)).collect()
    }

    #[test]
    fn a_list_is_read_whatever_marks_it_has() {
        let text = "- eins\n* zwei\n+ drei\n• vier\n[] fünf\n[ ] sechs\n[x] sieben\n- [x] acht\n- [X] neun\n- [ ] zehn\n1. elf\n2) zwölf\n\n    eingerückt\nohne Zeichen";
        assert_eq!(
            texts(&parse_list(text)),
            [
                ("eins", false),
                ("zwei", false),
                ("drei", false),
                ("vier", false),
                ("fünf", false),
                ("sechs", false),
                ("sieben", true),
                ("acht", true),
                ("neun", true),
                ("zehn", false),
                ("elf", false),
                ("zwölf", false),
                ("eingerückt", false),
                ("ohne Zeichen", false),
            ]
        );
    }

    #[test]
    fn boxes_from_a_mail_or_chat_are_read_too() {
        let lines = parse_list("☐ offen\n□offen\n☑ fertig\n- ✓ fertig\n✔fertig");
        assert_eq!(
            texts(&lines),
            [
                ("offen", false),
                ("offen", false),
                ("fertig", true),
                ("fertig", true),
                ("fertig", true),
            ]
        );
    }

    #[test]
    fn marks_glued_to_a_word_are_no_marks() {
        let lines =
            parse_list("-kein Schritt\n**fett** gesagt\n1.5 Liter\n2024 planen\n[x]nicht\n-\n[]");
        assert_eq!(
            texts(&lines),
            [
                ("-kein Schritt", false),
                ("**fett** gesagt", false),
                ("1.5 Liter", false),
                ("2024 planen", false),
                ("[x]nicht", false),
            ]
        );
    }

    #[test]
    fn the_list_is_written_in_the_form_of_its_kind() {
        let items = [step("a", false), step("b", true)];
        assert_eq!(list_to_text(&items, ListKind::Task), "[] a\n[x] b");
        assert_eq!(list_to_text(&items, ListKind::Idea), "- a\n- [x] b");
        assert_eq!(list_to_github(&items, ListKind::Task), "- [ ] a\n- [x] b");
        assert_eq!(list_to_github(&items, ListKind::Idea), "- a\n- [x] b");
        for kind in [ListKind::Task, ListKind::Idea] {
            let text = list_to_text(&items, kind);
            assert_eq!(texts(&parse_list(&text)), [("a", false), ("b", true)]);
        }
    }

    #[test]
    fn unchanged_text_keeps_every_id() {
        let items = [step("a", false), step("b", true), step("c", false)];
        let lines = parse_list(&list_to_text(&items, ListKind::Task));
        assert_eq!(match_checklist(&items, &lines), items);
    }

    #[test]
    fn moved_lines_keep_their_ids() {
        let items = [step("a", false), step("b", false), step("c", false)];
        let out = match_checklist(&items, &parse_list("c\na\nb"));
        assert_eq!(
            out.iter().map(|c| c.id).collect::<Vec<_>>(),
            [items[2].id, items[0].id, items[1].id]
        );
    }

    #[test]
    fn a_reworded_line_keeps_its_id_and_a_new_one_gets_its_own() {
        let items = [step("Milch kaufen", false), step("Brot", false)];
        let out = match_checklist(&items, &parse_list("Milch kaufen (Hafer)\nBrot\nKäse"));
        assert_eq!(out[0].id, items[0].id);
        assert_eq!(out[1].id, items[1].id);
        assert!(items.iter().all(|i| i.id != out[2].id));
        assert_eq!(out[0].text, "Milch kaufen (Hafer)");
    }

    #[test]
    fn a_wholly_different_line_is_a_new_step() {
        let items = [step("Milch kaufen", true)];
        let out = match_checklist(&items, &parse_list("Steuer machen"));
        assert_ne!(out[0].id, items[0].id);
        assert!(!out[0].done);
    }

    #[test]
    fn ticks_follow_the_text_and_deleted_lines_are_gone() {
        let items = [step("a", false), step("b", false), step("c", true)];
        let out = match_checklist(&items, &parse_list("[x] a\n[] c"));
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].id, out[0].done), (items[0].id, true));
        assert_eq!((out[1].id, out[1].done), (items[2].id, false));
    }

    #[test]
    fn equal_lines_keep_their_order() {
        let items = [step("x", false), step("x", true)];
        let out = match_checklist(&items, &parse_list("x\nx"));
        assert_eq!([out[0].id, out[1].id], [items[0].id, items[1].id]);
    }

    #[test]
    fn plain_text_has_no_markdown() {
        assert_eq!(plain("# Titel"), "Titel");
        assert_eq!(plain("### **Fett** und _schräg_"), "Fett und schräg");
        assert_eq!(plain("> Zitat"), "Zitat");
        assert_eq!(plain("- [x] erledigt"), "erledigt");
        assert_eq!(plain("• Punkt"), "Punkt");
        assert_eq!(
            plain("Siehe [die Doku](https://x.de/a) und `code`"),
            "Siehe die Doku und code"
        );
        assert_eq!(plain("![Bild](a.png)"), "Bild");
        assert_eq!(plain("snake_case 2*3"), "snake_case 2*3");
        assert_eq!(plain("---"), "");
        assert_eq!(plain("```rust"), "");
    }

    #[test]
    fn the_title_is_the_first_line_with_text() {
        assert_eq!(
            title_from_note("\n  - Farben sammeln\n- zweite"),
            "Farben sammeln"
        );
        assert_eq!(title_from_note("• Punkt"), "Punkt");
        assert_eq!(title_from_note("Satz ohne Marker"), "Satz ohne Marker");
        assert_eq!(
            title_from_note("\n---\n## **Plan** für heute\ntext"),
            "Plan für heute"
        );
        assert_eq!(title_from_note("   \n"), "");
    }

    fn item(state: State, title: &str, note: &str, steps: &[(&str, bool)]) -> Item {
        let mut store = crate::Store::new();
        let mut new = crate::NewItem::new(title);
        new.note = note.into();
        let id = new.id;
        let target = if state == State::Idea {
            crate::Target::Idea
        } else {
            crate::Target::Focus
        };
        store.add(new, target, chrono::Utc::now()).unwrap();
        for (text, done) in steps {
            store.add_check(id, text, chrono::Utc::now()).unwrap();
            if *done {
                let check = store.get(id).unwrap().checklist.last().unwrap().id;
                store.toggle_check(id, check, chrono::Utc::now()).unwrap();
            }
        }
        if state == State::Done {
            store.finish(id, chrono::Utc::now()).unwrap();
        }
        store.get(id).unwrap().clone()
    }

    #[test]
    fn the_preview_shows_open_points_first_then_the_description() {
        let it = item(
            State::Focus,
            "T",
            "# Plan\n\nText mit **Fett**\n- Punkt",
            &[("fertig", true), ("offen", false)],
        );
        assert_eq!(
            preview_lines(&it, 3),
            [
                PreviewLine {
                    text: "offen".into(),
                    point: true
                },
                PreviewLine {
                    text: "Plan".into(),
                    point: false
                },
                PreviewLine {
                    text: "Text mit Fett".into(),
                    point: false
                },
            ]
        );
        assert_eq!(preview_lines(&it, 1).len(), 1);
        assert_eq!(preview_lines(&it, 9).last().unwrap().text, "Punkt");
        assert!(preview_lines(&it, 9).last().unwrap().point);
    }

    #[test]
    fn the_preview_skips_the_line_that_serves_as_title() {
        let it = item(State::Idea, "", "Erste Zeile\nzweite", &[]);
        assert_eq!(
            preview_lines(&it, 2),
            [PreviewLine {
                text: "zweite".into(),
                point: false
            }]
        );
        assert!(preview_lines(&item(State::Idea, "T", "", &[("x", true)]), 2).is_empty());
    }

    #[test]
    fn the_kind_follows_the_state() {
        assert_eq!(
            ListKind::of(&item(State::Idea, "a", "", &[])),
            ListKind::Idea
        );
        assert_eq!(
            ListKind::of(&item(State::Focus, "a", "", &[])),
            ListKind::Task
        );
        assert_eq!(
            ListKind::of(&item(State::Done, "a", "", &[])),
            ListKind::Task
        );
    }

    #[test]
    fn enter_goes_on_with_a_list_and_ends_it_on_an_empty_point() {
        use ListEnter::*;
        assert_eq!(list_enter("Text"), Plain);
        assert_eq!(list_enter(""), Plain);
        assert_eq!(list_enter("-text"), Plain);
        assert_eq!(list_enter("1.5 Liter"), Plain);
        assert_eq!(list_enter("- Milch"), Continue("- ".into()));
        assert_eq!(list_enter("  * Brot"), Continue("  * ".into()));
        assert_eq!(list_enter("9. neun"), Continue("10. ".into()));
        assert_eq!(list_enter("2) zwei"), Continue("3) ".into()));
        assert_eq!(list_enter("- [x] erledigt"), Continue("- [ ] ".into()));
        assert_eq!(list_enter("> Zitat"), Continue("> ".into()));
        assert_eq!(list_enter("- "), End(String::new()));
        assert_eq!(list_enter("-"), End(String::new()));
        assert_eq!(list_enter("  - "), End("- ".into()));
        assert_eq!(list_enter("    1. "), End("  1. ".into()));
        assert_eq!(list_enter("- [ ] "), End(String::new()));
        assert_eq!(list_enter("> "), End(String::new()));
    }
}
