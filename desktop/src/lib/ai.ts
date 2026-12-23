// The feedback line for a change by the AI assistant (plan 2.7, D50): what it did, in words.

import { t } from "./i18n";
import type { AiChange } from "./types";

export function aiText(change: AiChange): string {
  switch (change.kind) {
    case "checklist_added":
      return change.count === 1 ? t("Added a step") : t("Added {n} steps", { n: change.count });
    case "checklist_removed":
      return change.count === 1 ? t("Removed a step") : t("Removed {n} steps", { n: change.count });
    case "checklist_moved":
      return t("Moved a step");
    case "checklist_reordered":
      return t("Reordered the checklist");
    case "item_checked":
      return t("Ticked a step");
    case "item_unchecked":
      return t("Unticked a step");
    case "note_appended":
      return t("Added to the note");
    case "resource_added":
      return t("Attached {label}", { label: change.label });
    case "item_renamed":
      return t("Reworded a step");
    case "task_renamed":
      return t("Renamed the task: {title}", { title: change.title });
    case "task_added":
      if (change.place === "idea") return t("Added an idea: {title}", { title: change.title });
      return t("Added a task: {title}", { title: change.title });
    case "steps_added":
      return t("Added {n} steps to {title}", { n: change.count, title: change.title });
    case "task_deleted":
      return t("Deleted: {title}", { title: change.title });
  }
}
