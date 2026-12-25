# :material-history: Changelog Policy

Tryx changelog is generated automatically with `python-semantic-release`.

Generated file: `CHANGELOG.md`

Do not edit generated release sections manually.

## Source of Truth

- Conventional Commit messages from merged history on `main`
- Semantic version tags in format `vX.Y.Z`

## Version Bump Rules

- `feat` -> minor bump
- `fix` and `perf` -> patch bump
- `!` or `BREAKING CHANGE:` footer -> major bump

Commits outside release types (`docs`, `chore`, `ci`, etc.) are still tracked in git history but do not necessarily trigger a release.

## Minimum Entry Rules

Each release entry should include:

1. user-facing summary
2. affected modules (`client`, `events`, `types`, etc.)
3. migration notes if behavior changed
4. compatibility impact (if any)

## Unreleased (`dev`)

- **Upstream Alignment**: Updated `whatsapp-rust` submodule to `0.9.0+` (`a69d3e2a`), removed duplicate `buffa` protobuf runtime in favor of `waproto::protobuf`, and switched to `AnyHttpClient` closed dispatch.
- **New Namespaces**: Added `client.scheduled`, `client.chat_themes`, `client.assignments` (including offline `AssignmentsClient.read_persisted`), `client.quick_replies`, `client.settings`, `client.mex`, `client.bots` (`hatch_profile`), and `client.business`.
- **Root, Groups & Advanced**: Added `link_preview` / `generate_link_preview`, `groups.add_participants_with_history`, `labels.view` / `view_all` / `rebuild_if_uninitialized`, `chat_actions.set_keep_chats_archived`, and PDO history sync methods on `client.advanced`.
- **Events & Exceptions**: Added lazy `OnceLock` `Ev*` / `*Data` events across lifecycle, pairing, business, scheduled messages, chat themes, labels, and usernames; added `ServerRejectionError`, `TransportUnavailableError`, and `HttpStatusError` (subclassing `RuntimeError`).
- **VoIP & Runtime**: Added `CallHandle.media_stats()`, `offer_timeout_secs`, validated `VideoOrientation`, `ack_queue_limits`, and `StoreCaps` bitmask for `PythonStore`.

The release workflow produces these sections from commit metadata.

## API Surface Notes

Whenever a PyO3 class is added or removed:

- update Rust `add_class` registration
- update corresponding `.pyi`
- update API reference docs
- include change note in release entry
