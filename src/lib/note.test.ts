import { describe, expect, it } from "vitest";
import { mergeNote } from "./note";

describe("mergeNote", () => {
  it("takes over the stored note when the field is unchanged", () => {
    expect(mergeNote("a", "a", "a\n\nfinding")).toBe("a\n\nfinding");
  });

  it("keeps a finding appended while the user is typing", () => {
    expect(mergeNote("a", "a typed", "a\n\nfinding")).toBe("a typed\n\nfinding");
    expect(mergeNote("", "typed", "finding")).toBe("typed\n\nfinding");
    expect(mergeNote("a\n", "a\nb\n", "a\n\nfinding")).toBe("a\nb\n\nfinding");
  });

  it("ignores the echo of the user's own save", () => {
    expect(mergeNote("a", "a typed", "a typed")).toBe("a typed");
    expect(mergeNote("a typed", "a typed more", "a typed")).toBe("a typed more");
  });

  it("lets the user's text win over any other change", () => {
    expect(mergeNote("abc", "abc typed", "xyz")).toBe("abc typed");
  });
});
