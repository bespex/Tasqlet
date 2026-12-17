import { describe, expect, it } from "vitest";
import { enter, headings, highlight, indent, inlineHtml, outlineShown, toMarkdownList } from "./mdedit";

const text = (html: string) =>
  html
    .replace(/<[^>]+>/g, "")
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&amp;/g, "&");

describe("the description editor", () => {
  it("keeps the text as it is and only marks it", () => {
    const line = "Siehe **fett**, _schräg_, `code` und [Doku](https://x.de) <b>";
    expect(text(inlineHtml(line))).toBe(line);
    expect(inlineHtml("snake_case 2*3")).toBe("snake_case 2*3");
    const lines = highlight("# Titel\n- Punkt\n> Zitat\n```\n# kein Titel\n```\n---");
    expect(lines.map((l) => l.cls)).toEqual(["h1", "li", "q", "fence", "code", "fence", "hr"]);
  });

  it("goes on with a list on Enter, and ends it on an empty point", () => {
    expect(enter("- eins", 6)).toEqual({ lines: ["- eins", "- "], col: 2 });
    expect(enter("  3. drei", 9)).toEqual({ lines: ["  3. drei", "  4. "], col: 5 });
    expect(enter("- [x] fertig", 12)).toEqual({ lines: ["- [x] fertig", "- [ ] "], col: 6 });
    expect(enter("> Zitat", 7)).toEqual({ lines: ["> Zitat", "> "], col: 2 });
    expect(enter("- ", 2)).toEqual({ lines: [""], col: 0 });
    expect(enter("  - ", 4)).toEqual({ lines: ["- "], col: 2 });
    expect(enter("Text hier", 4)).toEqual({ lines: ["Text", " hier"], col: 0 });
  });

  it("moves a line in and out by two spaces", () => {
    expect(indent("- a", false)).toEqual({ line: "  - a", shift: 2 });
    expect(indent("   - a", true)).toEqual({ line: " - a", shift: -2 });
    expect(indent("- a", true)).toEqual({ line: "- a", shift: -0 });
  });

  it("turns pasted structured text into Markdown lists", () => {
    expect(toMarkdownList("Aus dem Chat:\n• eins\n  ◦ tiefer\n☐ offen\n☑ fertig\na) Buchstabe")).toBe(
      "Aus dem Chat:\n- eins\n  - tiefer\n- [ ] offen\n- [x] fertig\n- Buchstabe",
    );
  });

  it("finds the headings for the outline, and shows it from three on", () => {
    expect(headings("# A\ntext\n## **B**\n```\n# nicht\n```\n### C")).toEqual([
      { line: 0, level: 1, text: "A" },
      { line: 2, level: 2, text: "B" },
      { line: 6, level: 3, text: "C" },
    ]);
    expect(outlineShown(2, null)).toBe(false);
    expect(outlineShown(3, null)).toBe(true);
    expect(outlineShown(2, true)).toBe(true);
    expect(outlineShown(5, false)).toBe(false);
    expect(outlineShown(0, true)).toBe(false);
  });
});
