import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { act, mock } from "./backend";
import { sinceLabel } from "./format";
import { setLang } from "./i18n";
import { placeOf } from "./places";

const at = (days: number) => new Date(2026, 11, 13 - days, 9, 0).toISOString();
const now = new Date(2026, 11, 13, 15, 0);

describe("age of waiting and set-aside tasks (D58)", () => {
  beforeAll(() => setLang("en"));
  it("steps: today, yesterday, days, from eight weeks weeks", () => {
    expect(sinceLabel(at(0), now)).toBe("since today");
    expect(sinceLabel(at(1), now)).toBe("since yesterday");
    expect(sinceLabel(at(9), now)).toBe("since 9 days");
    expect(sinceLabel(at(55), now)).toBe("since 55 days");
    expect(sinceLabel(at(63), now)).toBe("since 9 weeks");
  });
});

describe("the marks in the preview follow the core", () => {
  beforeEach(() => mock.reset());
  const focus = () =>
    mock
      .snapshot()
      .items.filter((i) => i.state === "focus")
      .sort((a, b) => a.order - b.order);

  it("waiting goes to the end, lifts with start, and leaving focus clears it", async () => {
    const [first, second] = focus();
    await act({ kind: "set_waiting", id: second.id, waiting: true });
    expect(focus().at(-1)?.id).toBe(second.id);
    expect(focus().at(-1)?.waiting_since).toBeTruthy();
    await act({ kind: "set_waiting", id: first.id, waiting: true });
    expect(focus().find((i) => i.id === first.id)?.active).toBe(false);
    await act({ kind: "start", id: second.id });
    expect(mock.snapshot().items.find((i) => i.id === second.id)?.waiting_since).toBeNull();
    await act({ kind: "send_to", id: first.id, to: "idea" });
    const parked = mock.snapshot().items.find((i) => i.id === first.id)!;
    expect(parked.waiting_since).toBeNull();
    expect(parked.parked_at).toBeTruthy();
    expect(placeOf(parked)).toBe("parked");
  });

  it("an idea that was captured as an idea is not set aside, and unpark clears the mark", async () => {
    const idea = mock.snapshot().items.find((i) => i.state === "idea")!;
    expect(idea.parked_at ?? null).toBeNull();
    const [first] = focus();
    await act({ kind: "send_to", id: first.id, to: "idea" });
    await act({ kind: "unpark", id: first.id });
    expect(mock.snapshot().items.find((i) => i.id === first.id)?.parked_at).toBeNull();
  });
});
