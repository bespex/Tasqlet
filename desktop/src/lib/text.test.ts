import { describe, expect, it } from "vitest";
import { short } from "./text";

describe("short", () => {
  it("leaves short titles alone", () => expect(short("  Webhook-Auth ")).toBe("Webhook-Auth"));
  it("cuts long titles to 40 characters with an ellipsis", () => {
    const cut = short("x".repeat(60));
    expect(cut).toHaveLength(40);
    expect(cut.endsWith("…")).toBe(true);
  });
});
