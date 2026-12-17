//! Item model as described in `docs/KONZEPT.md` 2.1 and 2.2.
//!
//! Field names follow the data file (`items.json`), so the types serialize to exactly that shape.
//! The invariants between items (one `active`, gap-free `order`, …) are kept by [`crate::Store`],
//! which is why items are only handed out by reference.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

/// Identifier of an item, a checklist entry or a resource.
pub type Id = Ulid;

/// Where an item lives (`docs/KONZEPT.md` 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Raw thought, a growing note. Tab "Ideen", in an order of its own (Tasqlet-Android A48).
    Idea,
    /// Urgent, in a fixed order (#1, #2, …). Tab "Im Blick": the card "Im Fokus" and "Danach".
    Focus,
    /// Finished, stays searchable.
    Done,
}

impl State {
    /// Whether items in this state form a list with a gap-free `order` (focus and ideas).
    pub fn is_ordered(self) -> bool {
        matches!(self, State::Focus | State::Idea)
    }
}

/// Kind of a work resource attached to an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceType {
    /// A web link.
    Url,
    /// A file or a folder.
    File,
    /// A mail: `.eml` file, `mailto:` or `mid:` link.
    Mail,
}

/// A link, file or mail that belongs to an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    pub id: Id,
    #[serde(rename = "type")]
    pub kind: ResourceType,
    pub target: String,
    /// Own label; `None` means the smart label derived from `target` is shown.
    pub label: Option<String>,
    /// Last time it was opened from Tasqlet; ranks the visible resources.
    pub used_at: Option<DateTime<Utc>>,
}

/// One line of an item's checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: Id,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

/// A task, idea or note.
///
/// Fields that may be left out of a hand-written file have serde defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: Id,
    /// May be empty; promoting an item without title takes the first note line.
    #[serde(default)]
    pub title: String,
    pub state: State,
    /// Only in focus, at most one, always at `order` 0.
    #[serde(default)]
    pub active: bool,
    /// Only in focus, at most one: the task left when another one was taken over.
    #[serde(default)]
    pub last_active: bool,
    /// Gap-free from 0 within focus and within the ideas; 0 when done.
    #[serde(default)]
    pub order: u32,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub checklist: Vec<ChecklistItem>,
    #[serde(default)]
    pub resources: Vec<Resource>,
    /// Only noted, never evaluated (D2).
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub done_at: Option<DateTime<Utc>>,
    /// The task hangs on someone else ("wartet", D58). Only in focus, never active; a mark, not a state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_since: Option<DateTime<Utc>>,
    /// Set aside from focus with "Zu Ideen" ("Zurückgestellt", D58). Only in the ideas; an idea captured
    /// as such never has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parked_at: Option<DateTime<Utc>>,
    /// First activated ("angefangen", D58); cleared when the item goes to the ideas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    /// Fields of a newer version that this one does not know. Kept and written back, so a device
    /// never deletes what it cannot read (D58): the sync would pass the loss on to every device.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Item {
    /// The title, or the first note line if the title is blank (see [`title_from_note`]).
    pub fn effective_title(&self) -> String {
        if self.title.trim().is_empty() {
            title_from_note(&self.note)
        } else {
            self.title.clone()
        }
    }
}

/// Title derived from a note: its first non-blank line, without a leading list marker.
///
/// Returns an empty string for an empty note; the interface shows its own placeholder then.
pub fn title_from_note(note: &str) -> String {
    note.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| {
            line.trim_start_matches(['-', '*', '•'])
                .trim_start()
                .to_string()
        })
        .unwrap_or_default()
}

/// A title that starts with an emoji, such as "🦷 Zahnarzt anrufen" or "🦷Zahnarzt anrufen",
/// split into the emoji and the rest. The phone shows the emoji in place of the item's number (Tasqlet-Android
/// A33); the title itself stays as typed. `None` if the title does not start that way or has
/// nothing after the emoji.
pub fn title_icon(title: &str) -> Option<(&str, &str)> {
    let mut chars = title.char_indices().peekable();
    let (_, first) = chars.next()?;
    let mut end = first.len_utf8();
    if is_regional_indicator(first) {
        // A flag is a pair of regional indicators.
        match chars.next() {
            Some((i, c)) if is_regional_indicator(c) => end = i + c.len_utf8(),
            _ => return None,
        }
    } else if !is_pictographic(first) {
        return None;
    }
    // Variation selector, skin tone, keycap, tags, and further emoji joined by ZWJ.
    while let Some(&(i, c)) = chars.peek() {
        match c {
            '\u{FE0F}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}' => {
                chars.next();
                end = i + c.len_utf8();
            }
            '\u{200D}' => {
                chars.next();
                match chars.next() {
                    Some((j, d)) if is_pictographic(d) => end = j + d.len_utf8(),
                    _ => return None,
                }
            }
            _ => break,
        }
    }
    let rest = title[end..].trim_start();
    if rest.is_empty() {
        return None;
    }
    Some((&title[..end], rest))
}

fn is_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// Characters that are shown as emoji (the ranges of Unicode's `Extended_Pictographic` that
/// matter in practice).
fn is_pictographic(c: char) -> bool {
    matches!(c,
        '\u{00A9}' | '\u{00AE}' | '\u{203C}' | '\u{2049}' | '\u{2122}' | '\u{2139}'
        | '\u{2194}'..='\u{21AA}' | '\u{231A}'..='\u{23FF}' | '\u{24C2}'
        | '\u{25AA}'..='\u{25FE}' | '\u{2600}'..='\u{27BF}' | '\u{2934}'..='\u{2935}'
        | '\u{2B05}'..='\u{2B55}' | '\u{3030}' | '\u{303D}' | '\u{3297}' | '\u{3299}'
        | '\u{1F000}'..='\u{1FAFF}')
}

/// Where a newly captured item goes (`docs/KONZEPT.md` 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Active on #1 right away; the previous #1 moves to #2.
    Now,
    /// End of the focus list; the current work stays.
    Focus,
    /// To the top of the ideas, where new ideas have always appeared.
    Idea,
    /// To the end of the ideas ("Eingereiht" on the phone).
    IdeaLast,
}

/// Content of an item to be added. The id is chosen up front, so adding is deterministic and the
/// caller knows the new item without a lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewItem {
    pub id: Id,
    pub title: String,
    pub note: String,
    pub date: Option<NaiveDate>,
    pub checklist: Vec<String>,
    pub resources: Vec<NewResource>,
}

impl NewItem {
    /// A new item with a fresh id and the given title, everything else empty.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Ulid::generate(),
            title: title.into(),
            note: String::new(),
            date: None,
            checklist: Vec::new(),
            resources: Vec::new(),
        }
    }
}

/// A resource to attach to a new item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NewResource {
    #[serde(rename = "type")]
    pub kind: ResourceType,
    pub target: String,
    pub label: Option<String>,
}

#[cfg(test)]
mod tests {

    #[test]
    fn an_emoji_at_the_start_of_a_title_is_its_icon() {
        assert_eq!(
            title_icon("🦷 Zahnarzt anrufen"),
            Some(("🦷", "Zahnarzt anrufen"))
        );
        assert_eq!(
            title_icon("⚡  Strom ablesen"),
            Some(("⚡", "Strom ablesen"))
        );
        assert_eq!(title_icon("❤️ Geschenk"), Some(("❤️", "Geschenk")));
        assert_eq!(title_icon("👍🏽 Feedback"), Some(("👍🏽", "Feedback")));
        assert_eq!(title_icon("👩‍💻 Code-Review"), Some(("👩‍💻", "Code-Review")));
        assert_eq!(title_icon("🇩🇪 Steuer"), Some(("🇩🇪", "Steuer")));
        // Phone keyboards put the emoji straight before the text.
        assert_eq!(
            title_icon("🦷Zahnarzt anrufen"),
            Some(("🦷", "Zahnarzt anrufen"))
        );
        assert_eq!(
            title_icon("🙋🏻\u{200d}♂️Quartalsbericht"),
            Some(("🙋🏻\u{200d}♂️", "Quartalsbericht"))
        );
    }

    #[test]
    fn a_title_without_a_leading_emoji_has_no_icon() {
        for title in [
            "Zahnarzt 🦷",
            "🦷",
            "🦷   ",
            "",
            "1 Punkt",
            "#2 Plan",
            "Über 🦷",
        ] {
            assert_eq!(title_icon(title), None, "{title:?}");
        }
    }
    use super::*;

    #[test]
    fn title_from_note_takes_first_non_blank_line_without_marker() {
        assert_eq!(
            title_from_note("\n  - Farben sammeln\n- zweite"),
            "Farben sammeln"
        );
        assert_eq!(title_from_note("• Punkt"), "Punkt");
        assert_eq!(title_from_note("Satz ohne Marker"), "Satz ohne Marker");
        assert_eq!(title_from_note("   \n"), "");
    }

    #[test]
    fn state_and_resource_type_serialize_lowercase() {
        assert_eq!(serde_json::to_string(&State::Focus).unwrap(), "\"focus\"");
        assert_eq!(
            serde_json::to_string(&ResourceType::Mail).unwrap(),
            "\"mail\""
        );
    }
}
