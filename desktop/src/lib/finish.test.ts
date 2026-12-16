import { beforeAll, describe, expect, it } from "vitest";
import { setLang } from "./i18n";
import { mock } from "./backend";
import { doneTitle, finishOutcome, openSteps } from "./finish";
import type { Item } from "./types";

const item = (done: boolean[]): Item => ({
  ...mock.snapshot().items[0],
  title: "CORE-418 Webhook-Auth",
  checklist: done.map((d, n) => ({ id: `c${n}`, text: `step ${n}`, done: d })),
});

describe("finishing", () => {
  beforeAll(() => setLang("en"));
  it("names the task and offers the rest only with open steps", () => {
    const out = finishOutcome(item([true, false, false]));
    expect(out.message).toBe("Done: CORE-418 Webhook-Auth");
    expect(out.follow?.label).toBe("2 steps open: as a new task");
    expect(out.follow?.change).toEqual({
      kind: "split_rest",
      id: expect.any(String),
      note: "Rest of CORE-418 Webhook-Auth",
    });
    expect(finishOutcome(item([true, true])).follow).toBeUndefined();
    expect(finishOutcome(item([])).follow).toBeUndefined();
  });
  it("counts and words the open steps", () => {
    expect(openSteps(item([false, true]))).toBe(1);
    expect(doneTitle(item([false, true]))).toBe("Done (1 step open)");
    expect(doneTitle(item([true]))).toBe("Done");
  });
});
