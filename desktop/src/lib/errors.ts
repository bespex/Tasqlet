// Translates common technical backend/system error strings into clear, actionable messages (T81).
import { t } from "./i18n";

export function friendlyError(error: unknown): string {
  const raw = error instanceof Error ? error.message : String(error);
  const lower = raw.toLowerCase();

  if (lower.includes("keyring") || lower.includes("secret service") || lower.includes("collection is locked")) {
    return t("The system keyring is locked or unavailable. Unlock it and try again.");
  }
  if (lower.includes("permission denied") || lower.includes("access denied")) {
    return t("Permission denied. Check the folder or file rights.");
  }
  if (lower.startsWith("not found:") || lower.includes("no such file")) {
    return t("The file or folder was not found.");
  }
  if (lower.includes("clipboard")) {
    return t("Could not access the clipboard.");
  }
  if (lower.includes("timed out") || lower.includes("timeout")) {
    return t("The operation timed out. Try again in a moment.");
  }
  if (lower.includes("connection refused") || lower.includes("network") || lower.includes("dns")) {
    return t("No network connection. Check your internet connection and try again.");
  }
  return raw;
}
