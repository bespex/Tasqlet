/** A title for a message: cut to about 40 characters, with an ellipsis (docs/Review.md R10). */
export function short(text: string, max = 40): string {
  const clean = text.trim();
  return clean.length > max ? `${clean.slice(0, max - 1).trimEnd()}…` : clean;
}
