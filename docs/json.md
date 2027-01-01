# JSON output

`provefinch` prints one JSON object on stdout when `--json` is passed to
`init`, `check`, `new`, `github` or `upgrade`. Human text and warnings go to
stderr, in plain text. Without `--json`, output is plain text only.

All field names and value types below are stable for schema `1`. Unknown
fields must be ignored by readers.

## Common fields

| Field | Type | Meaning |
|---|---|---|
| `provefinch` | string | Tool version, for example `"0.1.2"`. Present in every JSON object. |
| `schema` | integer | JSON schema version. Always `1` in this release. |
| `kind` | string | Present on success: `"init"`, `"check"`, `"new"`, `"github"` or `"upgrade"`. |
| `error` | object | Present instead of `kind` when the command fails. See [Errors](#errors). |

## Exit codes

| Exit code | Meaning |
|---|---|
| `0` | The command succeeded and, for `new`, every requested piece of evidence was fetched. |
| `1` | `new` wrote the case folder, but some evidence is missing. Read `missing`. |
| `2` | An error. Nothing was written, or `check` found the config invalid. Read `error`. |

## `init`

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "kind": "init",
  "dir": "/home/user/CVE-2026-114516",
  "files": ["cve.toml", "LLM-CONFIG-PROMPT.md", "seed-osv.json"],
  "fields_to_fill": 3,
  "warnings": [],
  "next": "give LLM-CONFIG-PROMPT.md to your agent"
}
```

| Field | Type | Meaning |
|---|---|---|
| `dir` | string | Absolute path of the created seed folder. |
| `files` | array of strings | File names written, relative to `dir`. With `--force`, may include `cve.generated.toml`. |
| `fields_to_fill` | integer | Number of lines in the seed `cve.toml` that still contain `TODO`. |
| `warnings` | array of strings | Warning messages, without the `"warning: "` prefix. The same messages are printed to stderr with the prefix. |
| `next` | string | One-line next step: `"give LLM-CONFIG-PROMPT.md to your agent"`. |

## `check`

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "kind": "check",
  "path": "cve.toml",
  "valid": true,
  "fields_missing": 0,
  "fix_commits": ["1234567890abcdef1234567890abcdef12345678"],
  "warnings": []
}
```

`check` uses no network and writes nothing. A valid config exits `0`. An
invalid config exits `2` with an error object whose code is `invalid_config`.

| Field | Type | Meaning |
|---|---|---|
| `path` | string | The config path as given on the command line. |
| `valid` | boolean | Always `true` on success; the error object is returned when invalid. |
| `fields_missing` | integer | Always `0` on success. |
| `fix_commits` | array of strings | Normalized, full 40-character fix commit SHAs from the config. |
| `warnings` | array of strings | Always empty for a valid config. |

## `new`

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "kind": "new",
  "dir": "/home/user/example-CVE-2025-0001-exploit-provefinch",
  "files": ["README.md", "cve.json"],
  "missing": [
    {
      "what": "commit",
      "where": "1234567890abcdef1234567890abcdef12345678",
      "reason": "HTTP 404"
    }
  ],
  "warnings": [],
  "status": "unverified",
  "next": "read missing and retry later"
}
```

| Field | Type | Meaning |
|---|---|---|
| `dir` | string | Absolute path of the generated case folder. |
| `files` | array of strings | Paths written, relative to `dir`, such as `"README.md"` or `"evidence/commits/1234567.patch"`. |
| `missing` | array of objects | Evidence that was requested but could not be fetched. Empty on exit `0`. Each entry has `what`, `where` and `reason`. |
| `missing[].what` | string | Kind of evidence: `"advisory"` (OSV record), `"commit"` (fix commit) or `"source"` (source file snapshot). |
| `missing[].where` | string | Identifier, URL or path that could not be fetched. |
| `missing[].reason` | string | Short reason, usually the HTTP status or error message. |
| `warnings` | array of strings | Warning messages, without the `"warning: "` prefix. Includes OSV repository or commit mismatches, skipped unsafe source paths and kept edited files. |
| `status` | string | Always `"unverified"` for a generated case file. Other values in `cve.json` are `"reproduced"` and `"verified"`, set only by hand after a lab run. |
| `next` | string | `"read evidence/README.md and LLM-PROMPT.md"` on exit `0`; `"read missing and retry later"` on exit `1`. |

`--offline` never produces `missing` entries and exits `0`.

## `github`

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "kind": "github",
  "repo_name": "n8n-CVE-2025-68613-exploit-provefinch",
  "description": "CVE-2025-68613: n8n Sandbox escape and arbitrary code execution",
  "topics": ["cve", "exploit", "provefinch"],
  "homepage": null,
  "commands": ["gh repo create ..."]
}
```

| Field | Type | Meaning |
|---|---|---|
| `repo_name` | string | Default repository name: `<product>-<id>-exploit-provefinch`. |
| `description` | string | Suggested GitHub repository description. |
| `topics` | array of strings | Suggested GitHub topics, including defaults and user topics. |
| `homepage` | string or null | Suggested homepage URL, or `null` when none applies. |
| `commands` | array of strings | Suggested `git`/`gh` commands for the user. `provefinch` never runs them. |

## `upgrade`

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "kind": "upgrade",
  "current": "0.1.1",
  "latest": "0.1.2",
  "updated": true,
  "path": "/home/user/.local/bin/provefinch"
}
```

`upgrade` looks up the latest GitHub release, verifies its SHA-256 and installs
it over the running executable. When the current version is the latest (or
newer), `updated` is `false` and nothing is replaced.

| Field | Type | Meaning |
|---|---|---|
| `current` | string | Version of the running binary. |
| `latest` | string | Latest GitHub release version, without the `v` prefix. |
| `updated` | boolean | Whether the running binary was replaced. |
| `path` | string | Absolute path of the running binary. |

## Errors

When a command fails with `--json`, stdout holds one object with an `error`
object and no `kind`:

```json
{
  "provefinch": "0.1.2",
  "schema": 1,
  "error": {
    "code": "invalid_config",
    "message": "invalid config: missing required field(s): product",
    "next": "Correct cve.toml, then run `provefinch check cve.toml` again."
  }
}
```

| Field | Type | Meaning |
|---|---|---|
| `error.code` | string | One of the codes below. |
| `error.message` | string | Plain message; the same text is printed to stderr prefixed with `error: `. |
| `error.next` | string | One-line next step for the user or agent. |

| `error.code` | When | `error.next` |
|---|---|---|
| `usage` | Unknown command, missing argument, bad flag, or `init` input has no CVE or GHSA ID. | Run `provefinch <command> --help` and correct the command. |
| `not_found` | No OSV record for an `init` identifier, or a config/file path does not exist. | Check the CVE or GHSA number, or the path, with the user and try again. |
| `invalid_config` | TOML parse error, missing required field, bad CVE/GHSA ID, bad commit SHA or invalid value in `cve.toml`. | Correct cve.toml, then run `provefinch check cve.toml` again. |
| `output_exists` | Output folder exists and is not empty (or is not a folder), or `--force` was refused because the folder was not generated by provefinch. | Choose another --out folder. Use --force only if the user agrees. |
| `network` | HTTP, TLS or DNS failure, or HTTP 429 rate limit (after one retry). | Try once more, then tell the user. |
| `upgrade` | Release lookup payload, SHA-256 check, archive extraction or binary replacement failed during `upgrade`. | Retry `provefinch upgrade`, or reinstall with the install script from the README. |
| `error` | I/O, template, date, JSON parsing or other unexpected failure. | Stop, and give the user this message. |

## `cve.json` in a case folder

The case folder contains `cve.json`, written by `new`, with these fields:

| Field | Type | Meaning |
|---|---|---|
| `schema_version` | integer | Always `1`. |
| `generated_by` | string | `"provefinch <version>"`. |
| `generated_at` | string | Generation date, `YYYY-MM-DD`. |
| `status` | string | `"unverified"` (default and the only value provefinch writes), `"reproduced"` or `"verified"`. |
| `id` | string | CVE or GHSA ID. |
| `product` | string | Product name from `cve.toml`. |
| `repo` | string | `owner/name` GitHub repository. |
| `title` | string | Case title. |
| `advisory.label` | string | Advisory ID or URL label. |
| `advisory.url` | string | Primary advisory URL. |
| `cve_url` | string | CVE record URL (may be a GHSA-derived URL for `cve.json`). |
| `nvd_url` | string | NVD record URL. |
| `osv_url` | string | OSV record URL. |
| `affected` | string or null | Affected version range from the config. |
| `patched` | string or null | Patched version from the config. |
| `seo.description` | string | Suggested repository description. |
| `seo.topics` | array of strings | Suggested topics. |
| `seo.homepage` | string or null | Suggested homepage. |
| `seo.keywords` | array of strings | Keyword list. |
| `fix_commits` | array of objects | One per fix commit, in config order. |
| `fix_commits[].sha` | string | Full commit SHA. |
| `fix_commits[].short_sha` | string | First 7 characters of the SHA. |
| `fix_commits[].url` | string | GitHub commit URL. |
| `fix_commits[].subject` | string or null | Commit subject, when fetched. |
| `fix_commits[].date` | string or null | Commit date, when fetched. |
| `fix_commits[].fetched` | boolean | Whether the patch was fetched. |
| `fix_commits[].files` | array of objects | Changed files: `path`, `added`, `removed`, `category` (`"source"`, `"test"` or `"lock"`). |
| `fix_commits[].patch` | string or null | `evidence/commits/<short_sha>.patch`, or a GitHub `.patch` URL with `--no-source-snapshot`; `null` if not fetched. |
| `source_files` | array of objects | Source files captured at the fix commit. Each has `commit`, `short_commit`, `path`, `url`, and `local_path` unless `--no-source-snapshot` was used. |
| `llm_prompt` | string | Always `"LLM-PROMPT.md"`. |
| `llm_verify_prompt` | string | Always `"LLM-VERIFY-PROMPT.md"`. |
| `repro` | string or null | Optional lab reproduction block from `cve.toml`. |
| `has_osv_record` | boolean | Whether `evidence/advisory.json` was written. |
