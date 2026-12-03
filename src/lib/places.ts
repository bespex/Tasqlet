// Where an item can be (D45): every place has one symbol. It marks the place and sits on every action
// that moves an item there, so the same thing always looks the same. Components take icons from here.
import { CircleCheckBig, Forward, Lightbulb, ListEnd, ListOrdered, ListStart, Target, Zap } from "@lucide/svelte";
import { t } from "./i18n";
import type { Item } from "./types";

/** "now" is the task in focus (#1), "tasks" the list behind it. */
export type Place = "now" | "tasks" | "intermezzo" | "idea" | "delegated" | "done";
type Icon = typeof Target;

export const icons: Record<Place, Icon> & { next: Icon; end: Icon } = {
  now: Target,
  tasks: ListOrdered,
  intermezzo: Zap,
  idea: Lightbulb,
  delegated: Forward,
  done: CircleCheckBig,
  /** "As next": to #2 of the tasks. */
  next: ListStart,
  /** To the end of the tasks. */
  end: ListEnd,
};

export function placeName(place: Place): string {
  switch (place) {
    case "now":
      return t("In focus");
    case "tasks":
      return t("Tasks");
    case "intermezzo":
      return t("In between");
    case "idea":
      return t("Ideas");
    case "delegated":
      return t("Delegated");
    case "done":
      return t("Done");
  }
}

export const placeOf = (item: Item): Place => (item.state === "focus" ? (item.active ? "now" : "tasks") : item.state);
