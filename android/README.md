# Tasqlet Android

The Android companion of [Tasqlet](https://github.com/bespex/Tasqlet), a personal focus and notes tool:
the same tasks and ideas as on the desktop, on your phone, synced through storage you choose, end-to-end
encrypted.

Status: draft. There is no app yet. The design is in the Tasqlet repository
(`docs/KONZEPT-ANDROID.md`, in German).

## What is here

- [`providers/`](providers/): the list of storage providers the apps offer in their setup assistant
  (S3-compatible services first), with its JSON schema.
- `scripts/validate_providers.py`: checks the list against the schema.

## License

MIT, see [LICENSE](LICENSE).
