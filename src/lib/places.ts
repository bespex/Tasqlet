// Where an item can be (D45, names D53): every place has one symbol. It marks the place and sits on every action
// that moves an item there, so the same thing always looks the same. Components take icons from here.
import { CircleCheckBig, CircleDot, Focus, Lightbulb, ListEnd, ListOrdered, ListStart } from "@lucide/svelte";
import { t } from "./i18n";
import type { Item } from "./types";

/** "now" is the task in focus (#1), "then" the list behind it; both are on the page "In view". */
export type Place = "now" | "then" | "parked" | "idea" | "done";
type Icon = typeof CircleDot;

export const icons: Record<Place, Icon> & { view: Icon; next: Icon; end: Icon } = {
  now: CircleDot,
  then: ListOrdered,
  idea: Lightbulb,
  /** A task set aside with "To ideas" (D58): the ideas' symbol, it stands above them. */
  parked: Lightbulb,
  done: CircleCheckBig,
  /** The page "In view": #1 and the list behind it. */
  view: Focus,
  /** "As next": to #2. */
  next: ListStart,
  /** To the end of "Then". */
  end: ListEnd,
};

export function placeName(place: Place): string {
  switch (place) {
    case "now":
      return t("In focus");
    case "then":
      return t("Then");
    case "parked":
      return t("Set aside");
    case "idea":
      return t("Ideas");
    case "done":
      return t("Done");
  }
}

export const placeOf = (item: Item): Place =>
  item.state === "focus"
    ? item.order === 0
      ? "now"
      : "then"
    : item.state === "idea" && item.parked_at
      ? "parked"
      : item.state;
