import { describe, expect, it } from "vitest";
import list from "../../../crates/tasqlet-sync/providers/v1/providers.json";
import { de } from "./i18n.de";
import { setLang } from "./i18n";
import { accessFields, endpointFields, problemText, saveText, storageText } from "./sync";
import type { Provider, SyncProblem, SyncStep } from "./types";

const providers = list.providers as unknown as Provider[];
const b2 = providers.find((p) => p.id === "backblaze-b2")!;

describe("sync setup (Tasqlet-Android T19)", () => {
  it("asks the values of the endpoint before confirming it, the access after", () => {
    expect(endpointFields(b2)).toEqual([]);
    expect(accessFields(b2).map((f) => f.key)).toEqual(["bucket", "access_key_id", "secret_access_key"]);
    const r2: Provider = {
      ...b2,
      endpoint: { template: "https://{account}.r2.example.com", regions: [] },
      fields: [{ key: "account", label: { de: "Konto", en: "Account" }, secret: false }, ...b2.fields],
    };
    expect(endpointFields(r2)).toEqual(["account"]);
    expect(accessFields(r2).map((f) => f.key)).not.toContain("account");
  });

  it("has a German message for every kind of failure and save error", () => {
    setLang("en");
    const kinds: SyncProblem[] = [
      "unreachable",
      "unauthorized",
      "forbidden",
      "not_found",
      "clock_skew",
      "unavailable",
      "inconsistent",
      "other",
    ];
    const steps: SyncStep[] = ["write", "delete"];
    const texts = kinds.flatMap((k) => steps.map((s) => problemText(k, s)));
    for (const text of texts) expect(de[text], text).toBeTruthy();
    expect(problemText("forbidden", "delete")).not.toBe(problemText("forbidden", "write"));
    for (const code of ["too_short", "wrong_passphrase", "vault_exists", "no_vault"]) {
      expect(de[saveText(code)], code).toBeTruthy();
    }
    expect(saveText("transport:unauthorized:403")).toBe(problemText("unauthorized", "connect"));
    expect(de["The keyring did not take the key: {detail}"]).toBeTruthy();
  });

  it("names the storage by provider and bucket, or by folder", () => {
    const s3 = {
      kind: "s3" as const,
      provider: "backblaze-b2",
      endpoint: "https://s3.eu-central-003.backblazeb2.com",
      region: "eu-central-003",
      addressing: "path" as const,
      bucket: "tasks",
      prefix: "",
      access_key_id: "id",
    };
    expect(storageText(s3, providers)).toBe("Backblaze B2 · tasks");
    expect(storageText({ kind: "folder", path: "/home/me/Sync" }, providers)).toBe("/home/me/Sync");
  });
});
