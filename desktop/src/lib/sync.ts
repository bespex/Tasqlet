// The setup of the sync (Tasqlet-Android T19): what the assistant derives from the provider list and
// how it tells the user what went wrong. The rules themselves are in `tasqlet_sync`.
import { t, type Lang } from "./i18n";
import type { Provider, ProviderText, SyncProblem, SyncRunProblem, SyncStep, SyncStorage } from "./types";

/** Fields every S3 setup has; the other fields of a provider go into its endpoint. */
export const S3_FIELDS = ["bucket", "access_key_id", "secret_access_key"];

/** The text in the user's language. */
export const pick = (text: ProviderText, lang: Lang): string => text[lang];

/** Field keys the endpoint template names, `{region}` aside: they are asked before the endpoint is
 *  confirmed, everything else after (A7). */
export function endpointFields(p: Provider): string[] {
  return [...p.endpoint.template.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).filter((k) => k !== "region");
}

/** The fields asked after the endpoint is confirmed: bucket, key ID, secret and any others. */
export function accessFields(p: Provider) {
  const before = endpointFields(p);
  return p.fields.filter((f) => !before.includes(f.key));
}

/** The message for a failed connection test (A24); the detail goes below it. */
export function problemText(kind: SyncProblem, step: SyncStep): string {
  switch (kind) {
    case "unreachable":
      return t("The storage cannot be reached. Check the network connection and the address.");
    case "unauthorized":
      return t("The storage rejects the key. Check key ID, key and region; at Backblaze a key belongs to one region.");
    case "forbidden":
      return step === "delete"
        ? t("The key may not delete. Tasqlet needs read, write and delete rights.")
        : t("The key is valid but not allowed here. Is it made for this bucket, with read and write rights?");
    case "not_found":
      return t("The bucket or folder does not exist. Check the name.");
    case "clock_skew":
      return t("The clock of this computer is off. Set it right, then test again.");
    case "unavailable":
      return t("The storage cannot serve right now (busy, full or a fault). Try again later.");
    case "inconsistent":
      return t("The storage does not give back what was written. Syncing over it would lose data.");
    default:
      return t("The test failed.");
  }
}

/** The message for a failed sync round (T21); the kinds of the connection test read as there. */
export function runText(kind: SyncRunProblem): string {
  switch (kind) {
    case "keyring":
      return t("The keys of the sync are missing from the keyring. Set up the sync again.");
    case "wrong_key":
      return t("The key in the keyring does not open the data in the storage. Set up the sync again.");
    case "no_vault":
      return t("There are no Tasqlet data in the storage any more. Set up the sync again.");
    case "unexpected":
      return t("The storage holds data Tasqlet does not understand. Is another version of Tasqlet syncing?");
    case "files":
      return t("Tasqlet could not write its files on this computer.");
    case "other":
      return t("The sync failed.");
    default:
      return problemText(kind, "connect");
  }
}

/** The message for a failed save; codes from the command `sync_save`. */
export function saveText(code: string): string {
  if (code === "too_short") return t("The passphrase needs at least 12 characters.");
  if (code === "wrong_passphrase") return t("The passphrase does not open the Tasqlet data in this storage.");
  if (code === "vault_exists") return t("Meanwhile there are Tasqlet data in this storage. Test again.");
  if (code === "no_vault") return t("There are no Tasqlet data in this storage any more. Test again.");
  if (code.startsWith("keyring:"))
    return t("The keyring did not take the key: {detail}", { detail: code.slice(8).trim() });
  const transport = /^transport:(\w+):/.exec(code);
  if (transport) return problemText(transport[1] as SyncProblem, "connect");
  return code;
}

/** One line for the storage: provider and bucket, or the folder. */
export function storageText(storage: SyncStorage, providers: Provider[]): string {
  if (storage.kind === "folder") return storage.path;
  const name = providers.find((p) => p.id === storage.provider)?.name ?? storage.provider;
  return `${name} · ${storage.bucket}`;
}
