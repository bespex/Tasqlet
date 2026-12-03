// The note is saved while typing (WorkCard, ElabEditor). Meanwhile someone else may change it too,
// e.g. the AI assistant appending a finding (plan 2.7). Such an addition is taken over instead of
// being overwritten by the next save.

/**
 * The text for the note field after the stored note changed from `base` (what the field was last
 * in step with) to `incoming`, while the field holds `local`. Text added at the end from outside is
 * kept below the user's own text; any other change from outside gives way to the user's text.
 */
export function mergeNote(base: string, local: string, incoming: string): string {
  if (incoming === base || incoming === local) return local;
  if (local === base) return incoming;
  const kept = base.trimEnd();
  if (!incoming.startsWith(kept)) return local;
  const added = incoming.slice(kept.length).trim();
  if (!added) return local;
  const own = local.trimEnd();
  return own ? `${own}\n\n${added}` : added;
}
