import { describe, expect, it } from "vitest";
import {
  act,
  capture,
  clearDone,
  inTauri,
  loadSnapshot,
  mock,
  oldDone,
  openAll,
  openResource,
  schemaVersion,
  undo,
  undoClearDone,
  watchChanged,
} from "./backend";
import { mockSnapshot } from "./mock-data";

describe("backend outside Tauri", () => {
  it("is not running in Tauri", () => {
    expect(inTauri()).toBe(false);
  });

  it("falls back to the mock", async () => {
    expect(await schemaVersion()).toBe(mock.schemaVersion);
    expect((await loadSnapshot()).items.length).toBeGreaterThan(0);
  });

  it("tells listeners in the preview about changes until they stop", async () => {
    mock.reset();
    let calls = 0;
    const stop = await watchChanged(() => calls++);
    await act({ kind: "pause" });
    expect(calls).toBe(1);
    stop();
    await act({ kind: "resume" });
    expect(calls).toBe(1);
  });
});

describe("mock data", () => {
  const items = mockSnapshot(new Date(2026, 10, 24, 10, 0)).items;
  const focus = items.filter((i) => i.state === "focus");

  it("has exactly one active item, on #1 of the focus list", () => {
    const active = items.filter((i) => i.active);
    expect(active).toHaveLength(1);
    expect(active[0].state).toBe("focus");
    expect(active[0].order).toBe(0);
  });

  it("keeps the focus order gapless", () => {
    expect(focus.map((i) => i.order).sort()).toEqual(focus.map((_, k) => k));
  });

  it("computes dates relative to now", () => {
    expect(items[0].date).toBe("2026-11-24");
  });
});

describe("act in the preview", () => {
  const focusTitles = async () =>
    (await loadSnapshot()).items
      .filter((i) => i.state === "focus")
      .sort((a, b) => a.order - b.order)
      .map((i) => `${i.title.slice(0, 4)}${i.active ? "*" : ""}`);

  it("finishing the active task leaves the next one ready; undo brings it back", async () => {
    mock.reset();
    const first = (await loadSnapshot()).items.find((i) => i.active)!;
    await act({ kind: "finish", id: first.id });
    // Done items stay out of the snapshot unless asked for (the elaboration of a search hit).
    expect((await loadSnapshot()).items.some((i) => i.id === first.id)).toBe(false);
    const after = await loadSnapshot(first.id);
    expect(after.items.some((i) => i.active)).toBe(false);
    expect(after.items.find((i) => i.id === first.id)!.state).toBe("done");
    await undo();
    expect((await focusTitles())[0]).toMatch(/\*$/);
  });

  it("pause and resume toggle the break", async () => {
    mock.reset();
    await act({ kind: "pause" });
    expect((await loadSnapshot()).on_break).toBe(true);
    await act({ kind: "resume" });
    expect((await loadSnapshot()).on_break).toBe(false);
  });

  it("checks steps, saves the note without an undo step and refuses blank steps", async () => {
    mock.reset();
    const item = (await loadSnapshot()).items.find((i) => i.active)!;
    await act({ kind: "add_check", id: item.id, text: " write test " });
    await expect(act({ kind: "add_check", id: item.id, text: "  " })).rejects.toThrow();
    const step = (await loadSnapshot()).items.find((i) => i.id === item.id)!.checklist.at(-1)!;
    expect(step.text).toBe("write test");
    await act({ kind: "toggle_check", id: item.id, check: step.id });
    await act({ kind: "set_note", id: item.id, note: "typed" });
    await undo(); // undoes the tick, not the note
    const now = (await loadSnapshot()).items.find((i) => i.id === item.id)!;
    expect(now.checklist.at(-1)!.done).toBe(false);
  });

  it("sending the active task back puts the next one on ready", async () => {
    mock.reset();
    const first = (await loadSnapshot()).items.find((i) => i.active)!;
    await act({ kind: "to_back", id: first.id });
    const snap = await loadSnapshot();
    expect(snap.items.some((i) => i.active)).toBe(false);
    const top = snap.items.filter((i) => i.state === "focus").sort((a, b) => a.order - b.order)[0];
    expect(top.id).not.toBe(first.id);
  });
});

describe("resources in the preview", () => {
  const current = async () => (await loadSnapshot()).items.find((i) => i.active)!;

  it("keeps the user's order when opening, and numbers by position after moving", async () => {
    mock.reset();
    const item = await current();
    const fourth = item.resources[3];
    await openResource(item.id, fourth.id);
    expect((await current()).resources.map((r) => r.id)).toEqual(item.resources.map((r) => r.id));
    await act({ kind: "move_resource", id: item.id, resource: fourth.id, delta: -9 });
    const after = await current();
    expect(after.resources[0].id).toBe(fourth.id);
    expect(after.resources.map((r) => r.digit)).toEqual([1, 2, 3, 4, 5]);
  });

  it("deletes an idea and brings it back with undo", async () => {
    mock.reset();
    const idea = (await loadSnapshot()).items.find((i) => i.state === "idea")!;
    await act({ kind: "delete", id: idea.id });
    expect((await loadSnapshot()).items.some((i) => i.id === idea.id)).toBe(false);
    await undo();
    expect((await loadSnapshot()).items.some((i) => i.id === idea.id)).toBe(true);
  });

  it("moves a checklist step", async () => {
    mock.reset();
    const item = await current();
    const [first, second] = item.checklist;
    await act({ kind: "move_check", id: item.id, check: first.id, delta: 1 });
    expect((await current()).checklist.slice(0, 2).map((c) => c.id)).toEqual([second.id, first.id]);
  });

  it("opening is no undo step; removing is", async () => {
    mock.reset();
    const item = await current();
    await openResource(item.id, item.resources[1].id);
    await expect(undo()).rejects.toThrow();
    await act({ kind: "remove_resource", id: item.id, resource: item.resources[0].id });
    expect((await current()).resources).toHaveLength(item.resources.length - 1);
    await undo();
    expect((await current()).resources).toHaveLength(item.resources.length);
  });

  it("refuses an unknown resource and opens all", async () => {
    mock.reset();
    const item = await current();
    await expect(openResource(item.id, "nope")).rejects.toThrow();
    await openAll(item.id);
    expect((await current()).resources.every((r) => r.used_at)).toBe(true);
  });
});

describe("multi-line quick entry in the preview", () => {
  const text = "Release vorbereiten\nmit dem Team\n- Changelog\n* Tag setzen";

  it("keeps every line as description, for tasks and ideas alike", async () => {
    for (const key of ["focus", "idea"] as const) {
      mock.reset();
      await capture(text, key);
      const item = (await loadSnapshot()).items.find((i) => i.title === "Release vorbereiten")!;
      expect(item.note).toBe("mit dem Team\n- Changelog\n* Tag setzen");
      expect(item.checklist).toEqual([]);
    }
  });
});

describe("clearing old finished entries", () => {
  const week = async () => (await oldDone()).find((c) => c.age === "week")!.count;

  it("deletes only what is older, and undo brings it back unless something else was changed", async () => {
    mock.reset();
    const before = mock.snapshot().items.length;
    const old = await week();
    expect(old).toBeGreaterThan(0);
    const cleared = await clearDone("week");
    expect(cleared.count).toBe(old);
    expect(mock.snapshot().items.length).toBe(before - old);
    expect(await week()).toBe(0);
    await undoClearDone(cleared.version);
    expect(mock.snapshot().items.length).toBe(before);

    const again = await clearDone("week");
    await capture("Something new", "focus");
    await expect(undoClearDone(again.version)).rejects.toThrow();
  });
});
