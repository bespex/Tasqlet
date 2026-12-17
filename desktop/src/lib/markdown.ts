// The list of an entry as text (docs/INHALT.md 3.2): written here only to fill the editor and to copy it out.
// Reading it back and matching it to the steps is the core's job (`markdown::parse_list`, `match_checklist`,
// action `set_checklist`); the form written here is the one the core writes (`list_to_text`, `list_to_github`).
import type { ChecklistItem, Item } from "./types";

/** A task shows its list as a checklist with boxes, an idea as bullet points (INHALT 3.1). */
export type ListKind = "task" | "idea";

export const listKind = (item: Pick<Item, "state">): ListKind => (item.state === "idea" ? "idea" : "task");

/**
 * The list as it stands in the editor: `[] Text` and `[x] Text` for a task, `- Text` for an idea (a ticked point
 * `- [x] Text`). With `github`, valid GitHub Markdown for copying: `- [ ] Text`, `- [x] Text`, `- Text`.
 */
export function listToText(list: Pick<ChecklistItem, "text" | "done">[], kind: ListKind, github = false): string {
  return list
    .map((c) => {
      if (kind === "idea") return `${c.done ? "- [x] " : "- "}${c.text}`;
      if (github) return `${c.done ? "- [x] " : "- [ ] "}${c.text}`;
      return `${c.done ? "[x] " : "[] "}${c.text}`;
    })
    .join("\n");
}

/** The mark a new line of the list starts with in the editor. */
export const lineMark = (kind: ListKind): string => (kind === "task" ? "[] " : "- ");
