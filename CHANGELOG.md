# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Renamed the crate, library, binary and texts from `cve-casefile` to `provefinch`.
- `provefinch init <CVE|GHSA|advisory URL>`: seed a `cve.toml` from just an
  identifier, prefetch OSV data (when available), and emit
  `LLM-CONFIG-PROMPT.md` so the user's own harness/model can research and
  complete `product`, `repo`, `fix_commits`, `title`, `type`, `description`,
  version ranges, and requirements.
- Clear post-`init` terminal reminders with the exact next commands.
- Documented the optional one-session workflow for capable coding harnesses
  (file + terminal + search + Docker/OrbStack), including the exact wrapper
  prompt and its limits.
- Added a tested-models compatibility table to the README, starting with
  DeepSeek V4.1 Flash 1214 (OpenCode).
- OSV commit extraction now finds fix commits even when GitHub labels them
  `WEB` instead of `FIX`.
- `LLM-PROMPT.md` handoff: a provider-agnostic prompt that asks your own harness
  and model to write the completed analysis directly into `README.md`.
- `LLM-VERIFY-PROMPT.md`: a second prompt for recording tested images, requests,
  statuses, and dates in `README.md` after a human verifies the PoC.
- Changed source/test snapshots under `evidence/source/`, plus repository paths
  referenced by the advisory (sanitizers, route registration, tests).
- Optional `repro`/`environment` config block copied into the README's
  Reproduction section.
- Animated terminal demo support: the LLM prompt asks for a small
  `assets/demo.svg` (or `.gif`) embedded directly after Proof of Concept.
- Shorter README template: Summary, Affected Versions, Requirements, Proof of
  Concept, Demo, Expected Output come first; deeper sections stay below.
- `docs/LLM-HANDOFF.md` with workflows for coding harnesses and chat-only models.
- Etherpad (CVE-2026-114516) sample config and generated case file.

## [0.1.0] - 2026-12-30

### Added

- Rust CLI with `new` and `github` commands.
- OSV advisory lookup with graceful offline fallback.
- Fix-commit patch download, file classification, and test-name hints.
- Markdown case-file templates with root-cause, patch-analysis, verification,
  impact, detection, timeline, FAQ, and references sections.
- Evidence output: `advisory.json`, raw `.patch` files, and a reading guide.
- GitHub/SEO metadata generation: description, normalized topics, homepage, and
  copy-paste `gh` commands.
- Standalone `provefinch-template/` GitHub template repository.
- Unit and CLI integration tests.
