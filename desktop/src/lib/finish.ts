// What finishing a task says, and the rest it may leave (docs/Review.md R5, D56).
import { t } from "./i18n";
import { short } from "./text";
import type { Act, Item } from "./types";

/** A second step offered in the message after a change. */
export interface Follow {
  label: string;
  change: Act;
  message: string;
}

export const openSteps = (item: Item): number => item.checklist.filter((c) => !c.done).length;

/** "2 steps open: as a new task". */
export const restLabel = (n: number): string =>
  n === 1 ? t("1 step open: as a new task") : t("{n} steps open: as a new task", { n });

/** The follow-up that makes the open steps a new task; undefined if none are open. */
export function restFollow(item: Item): Follow | undefined {
  const n = openSteps(item);
  return n
    ? {
        label: restLabel(n),
        change: { kind: "split_rest", id: item.id, note: t("Rest of {title}", { title: item.title.trim() }) },
        message: t("Rest added as a new task"),
      }
    : undefined;
}

/** The message after finishing: the title, and the rest of the open steps as a second action. */
export const finishOutcome = (item: Item): { message: string; follow?: Follow } => ({
  message: t("Done: {title}", { title: short(item.title) }),
  follow: restFollow(item),
});

/** The tooltip of ✓: open steps are named before finishing. */
export function doneTitle(item: Item): string {
  const n = openSteps(item);
  return n === 0 ? t("Done") : n === 1 ? t("Done (1 step open)") : t("Done ({n} steps open)", { n });
}

/** The message after converting (D62): a task became an idea, or an idea a task; both stand at the end. */
export const convertMessage = (item: Item): string =>
  item.state === "focus"
    ? t("Now an idea: {title}", { title: short(item.title || t("Untitled")) })
    : t("Now a task: {title}", { title: short(item.title || t("Untitled")) });
