import { describe, expect, it } from "vitest";
import { act, capture, loadSnapshot, mock, undo } from "./backend";
import { ageLabel, bullets } from "./format";
import { listToText } from "./markdown";
import { previewLines } from "./mock-markdown";
import { setLang } from "./i18n";

describe("brainstorming an idea", () => {
  it("a keyword grows over several thoughts into a task in focus, nothing is lost", async () => {
    mock.reset();
    await capture("Onboarding vereinfachen", "idea");
    const idea = () => mock.snapshot().items.find((i) => i.title === "Onboarding vereinfachen")!;
    const id = idea().id;
    await act({ kind: "brainstorm", id, text: "Willkommensmail kürzen" });
    await act({ kind: "brainstorm", id, text: "Checkliste für Tag 1" });
    await act({ kind: "brainstorm", id, text: "https://wiki.example.com/onboarding" });
    expect(idea().checklist.map((c) => c.text)).toEqual(["Willkommensmail kürzen", "Checkliste für Tag 1"]);
    expect(idea().note).toBe("");
    expect(idea().resources.map((r) => r.target)).toEqual(["https://wiki.example.com/onboarding"]);
    await act({ kind: "send_to", id, to: "focus" });
    const now = idea();
    expect(now.state).toBe("focus");
    expect(now.checklist).toHaveLength(2);
    expect(now.resources).toHaveLength(1);
    await expect(act({ kind: "brainstorm", id, text: "  " })).rejects.toThrow();
    await undo(); // back to the idea, thoughts kept
    expect(idea().state).toBe("idea");
    expect(idea().checklist).toHaveLength(2);
    expect((await loadSnapshot()).items.filter((i) => i.state === "idea").length).toBeGreaterThan(0);
  });
});

describe("ideas have an order of their own (D62)", () => {
  const ideas = () =>
    mock
      .snapshot()
      .items.filter((i) => i.state === "idea")
      .sort((a, b) => a.order - b.order)
      .map((i) => i.title);

  it("a new idea stands on top; into focus, set aside and converting move it as on the phone", async () => {
    mock.reset();
    await capture("Neu oben", "idea");
    expect(ideas()[0]).toBe("Neu oben");
    const last = ideas().at(-1)!;
    const id = (title: string) => mock.snapshot().items.find((i) => i.title === title)!.id;
    await act({ kind: "to_front", id: id(last) });
    expect(ideas()[0]).toBe(last);
    await expect(act({ kind: "to_front", id: id(last) })).rejects.toThrow();
    await act({ kind: "to_back", id: id(last) });
    expect(ideas().at(-1)).toBe(last);
    const task = mock.snapshot().items.find((i) => i.state === "focus")!;
    await act({ kind: "send_to", id: task.id, to: "idea" });
    expect(ideas().at(-1)).toBe(task.title);
    await act({ kind: "move_by", id: task.id, delta: -1 });
    expect(ideas().at(-2)).toBe(task.title);
  });
});

describe("the preview under a title (INHALT 4.11, mock of the core)", () => {
  const steps = (...open: string[]) => open.map((text, i) => ({ id: `s${i}`, text, done: false }));
  it("shows the open points first, then the description without Markdown", () => {
    const item = {
      title: "T",
      note: "# Plan\n\n**fett**",
      checklist: [{ id: "x", text: "fertig", done: true }, ...steps("a")],
    };
    expect(previewLines(item)).toEqual([
      { text: "a", point: true },
      { text: "Plan", point: false },
    ]);
    expect(previewLines({ title: "", note: "Erste Zeile\n- Punkt", checklist: [] })).toEqual([
      { text: "Punkt", point: true },
    ]);
  });
});

describe("the list as text (INHALT 3.2)", () => {
  const list = [
    { id: "a", text: "Milch", done: false },
    { id: "b", text: "Brot", done: true },
  ];
  it("is written in the form of its kind", () => {
    expect(listToText(list, "task")).toBe("[] Milch\n[x] Brot");
    expect(listToText(list, "idea")).toBe("- Milch\n- [x] Brot");
    expect(listToText(list, "task", true)).toBe("- [ ] Milch\n- [x] Brot");
  });
  it("keeps the ids of the steps when saved back", async () => {
    mock.reset();
    const item = mock.snapshot().items.find((i) => i.state === "focus" && i.checklist.length >= 2)!;
    const [first, second] = item.checklist;
    await act({ kind: "set_checklist", id: item.id, text: `[] ${second.text}\n[x] ${first.text} (neu)\n[] Dazu` });
    const after = mock.snapshot().items.find((i) => i.id === item.id)!.checklist;
    expect(after.map((c) => c.id).slice(0, 2)).toEqual([second.id, first.id]);
    expect(after[1]).toMatchObject({ text: `${first.text} (neu)`, done: true });
    expect(after).toHaveLength(3);
  });
});

describe("helpers", () => {
  it("takes bullets from a note without markers and blanks", () => {
    expect(bullets("- eins\n\n* zwei\n• drei\nvier")).toEqual(["eins", "zwei", "drei", "vier"]);
    expect(bullets("")).toEqual([]);
  });

  it("says roughly how long ago", () => {
    setLang("en");
    const now = new Date("2026-11-25T12:00:00Z");
    const ago = (ms: number) => new Date(now.getTime() - ms).toISOString();
    expect(ageLabel(ago(10_000), now)).toBe("just now");
    expect(ageLabel(ago(5 * 60_000), now)).toBe("5 min ago");
    expect(ageLabel(ago(3 * 3_600_000), now)).toBe("3 h ago");
    expect(ageLabel(ago(2 * 86_400_000), now)).toBe("2 d ago");
    setLang("de");
  });
});

describe("the actions of a line under Then", () => {
  const focus = () =>
    mock
      .snapshot()
      .items.filter((i) => i.state === "focus")
      .sort((a, b) => a.order - b.order);

  it("taking it into focus makes it #1 and the old one #2; undo puts it back", async () => {
    mock.reset();
    const [before, , line] = focus();
    await act({ kind: "start", id: line.id });
    const after = focus();
    expect([after[0].id, after[0].active]).toEqual([line.id, true]);
    expect([after[1].id, after[1].last_active]).toEqual([before.id, true]);
    await undo();
    expect(focus()[2].id).toBe(line.id);
  });

  it("putting it to the ideas closes the gap", async () => {
    mock.reset();
    const [, line, next] = focus();
    await act({ kind: "send_to", id: line.id, to: "idea" });
    expect(focus()[1].id).toBe(next.id);
    expect(focus().map((i) => i.order)).toEqual(focus().map((_, k) => k));
  });
});

describe("settings in the preview", () => {
  it("keeps language, position, autostart and forgets a Jira project", async () => {
    const { getSettings, setSettings, setAutostart, forgetJira } = await import("./backend");
    const first = await getSettings();
    expect(first.jira.length).toBeGreaterThan(0);
    await setSettings("en", "center");
    await setAutostart(true);
    await forgetJira(first.jira[0].project);
    const now = await getSettings();
    expect([now.language, now.popover_position, now.autostart]).toEqual(["en", "center", true]);
    expect(now.jira.map((j) => j.project)).not.toContain(first.jira[0].project);
  });
});

describe("elaboration helpers", () => {
  it("understands a typed day", async () => {
    const { parseDay } = await import("./format");
    const today = new Date(2026, 10, 25);
    expect(parseDay("", today)).toBeNull();
    expect(parseDay("2026-11-27", today)).toBe("2026-11-27");
    expect(parseDay("27.11.", today)).toBe("2026-11-27");
    expect(parseDay("1.2.27", today)).toBe("2027-02-01");
    expect(parseDay("3.4.2028", today)).toBe("2028-04-03");
    expect(parseDay("morgen", today)).toBe("2026-11-26");
    expect(parseDay("Today", today)).toBe("2026-11-25");
    expect(parseDay("31.02.", today)).toBeUndefined();
    expect(parseDay("bald", today)).toBeUndefined();
  });

  it("edits date and steps of any item", async () => {
    mock.reset();
    const item = mock.snapshot().items.find((i) => i.checklist.length > 1)!;
    await act({ kind: "set_date", id: item.id, date: "2026-12-01" });
    expect(mock.snapshot().items.find((i) => i.id === item.id)!.date).toBe("2026-12-01");
    await act({ kind: "set_date", id: item.id, date: null });
    expect(mock.snapshot().items.find((i) => i.id === item.id)!.date).toBeNull();
    const step = item.checklist[0];
    await act({ kind: "rename_check", id: item.id, check: step.id, text: "  neu  " });
    expect(mock.snapshot().items.find((i) => i.id === item.id)!.checklist[0].text).toBe("neu");
    await expect(act({ kind: "rename_check", id: item.id, check: step.id, text: " " })).rejects.toThrow();
    await act({ kind: "remove_check", id: item.id, check: step.id });
    expect(mock.snapshot().items.find((i) => i.id === item.id)!.checklist).toHaveLength(item.checklist.length - 1);
  });
});

describe("conflict copy", () => {
  it("is marked on the entry while the line is there, and gone once it is merged", async () => {
    mock.reset();
    await capture("Bericht", "idea");
    const item = () => mock.snapshot().items.find((i) => i.title === "Bericht")!;
    expect(item().conflict).toBe(false);
    await act({ kind: "set_note", id: item().id, note: "neu\n\n--- Konflikt vom 2026-12-17 09:00 UTC ---\nalt" });
    expect(item().conflict).toBe(true);
    await act({ kind: "set_note", id: item().id, note: "neu und alt" });
    expect(item().conflict).toBe(false);
  });
});
