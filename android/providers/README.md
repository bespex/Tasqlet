# Anbieterliste / Provider list

`providers.json` is the list of storage providers that the Tasqlet apps (desktop and Android) offer in their
setup assistant for syncing. It is loaded by the apps from this branch (`main`), each app also ships a copy
for offline use. Data only: no instructions, no credentials, no personal data.

## Add or change a provider

1. Edit `providers.json` (see `schema.json` for every field). Texts are given in German and English.
2. Run the check: `python3 scripts/validate_providers.py` (needs `jsonschema`).
3. Open a pull request. The CI runs the same check. What lands on `main` is live for all apps.

## Rules

- `tested` is `true` only after the app's connection test (write, read, list, delete an object) passed
  against this provider.
- `checked` is the date a person last verified price, free tier and steps on the provider's own pages.
  Prices are information only; say so and give the month.
- The endpoint is shown to the user and must be confirmed before credentials are entered. Use `https`.
- Fields that hold a secret must have `"secret": true`.
- Do not list a provider that cannot offer a key limited to one bucket unless the steps say how to keep
  the credentials safe.
