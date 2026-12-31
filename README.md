# cve-casefile

[![CI](https://github.com/wioui/cve-casefile/actions/workflows/ci.yml/badge.svg)](https://github.com/wioui/cve-casefile/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)

**Turn a public CVE advisory and its fix commit into a clean, evidence-backed
case file — not just another README with a payload glued on.**

`cve-casefile` is a Rust CLI for security researchers who publish CVE
reproductions. Start from only a CVE ID or advisory URL, or bring a prepared
config. It collects the primary evidence, renders a consistent repository
skeleton, and emits ready-to-use prompts so you can let your own harness and
model finish the research and analysis.

> **The tool is deliberately model-agnostic and human-in-the-loop.** It does
> not call an LLM, store API keys, or invent a root cause, exploitation path, or
> payload. It prepares the evidence and the instructions; you choose the model,
> and a human verifies the result.

## Tested models

`cve-casefile` is model-agnostic, but the LLM handoff prompts have only been
verified with the models below. Other models are expected to work if your
harness can read/write files, run terminal commands, and search the web — add a
row once you have tested one.

| Model | Harness | Status | Notes |
|---|---|---|---|
| DeepSeek V4.1 Flash 1214 | OpenCode | ✅ Works | Only model tested so far |

## Why this exists

A fix commit is usually the best public explanation of a vulnerability. The
tests added in that commit often describe the intended trigger in plain words.
That evidence is already public — it is just scattered across OSV, GitHub
advisories, commits, and sub-tests.

`cve-casefile` puts that evidence in one place, links it back to its sources,
and gives every case file the same structure. The result is faster to write,
easier to audit, and more trustworthy to readers.

## Start from only a CVE ID or advisory

No config yet? Start with the identifier and let your own harness and model fill
the research fields:

```bash
# CVE ID
cve-casefile init CVE-2026-140097

# GHSA ID
cve-casefile init GHSA-p4f5-76q4-ffq7

# Advisory URL containing either ID
cve-casefile init https://github.com/vitejs/vite/security/advisories/GHSA-p4f5-76q4-ffq7
```

That creates:

```text
CVE-2026-140097/
├── cve.toml              # seed; OSV fields prefilled, real research still TODO
├── LLM-CONFIG-PROMPT.md  # prompt for your harness to research and fill cve.toml
└── seed-osv.json         # optional OSV record, when available
```

1. Open the seed folder in your harness and say:

   ```text
   Read LLM-CONFIG-PROMPT.md in full, research the missing fields, and complete cve.toml. Do the magic.
   ```

   The model fills `product`, `repo`, `fix_commits`, `title`, `type`,
   `description`, `affected`, `patched`, `requirements`, optional `repro`, and
   the other config fields. It verifies prefilled values instead of trusting
   them blindly.

2. When `cve.toml` is complete, generate the case:

   ```bash
   cve-casefile new cve.toml
   ```

3. In the generated case folder, follow `LLM-PROMPT.md`; after lab verification,
   use `LLM-VERIFY-PROMPT.md`.

If OSV has no record for the identifier (some repository advisories are not
mirrored there yet), `init` still works — the prompt tells the model to find
the advisory with its own search.

`init` accepts `--out`, `--force`, and `--offline`, and prints the exact next
commands when it finishes.

### One-session workflow (capable coding harness)

The steps above are deliberately small and modular. If your harness can read and
write files, run terminal commands, search the web, and use Docker/OrbStack, you
can ask the agent to chain the whole flow in one session after `init`:

```text
Read LLM-CONFIG-PROMPT.md in full and complete cve.toml. Then run `cve-casefile new cve.toml --out ../case-output`, open that generated folder, read its LLM-PROMPT.md, and complete README.md. If Docker/OrbStack is available, run the PoC, record the real results in LLM-VERIFY-PROMPT.md, and follow that prompt too. Never invent verification results: if you cannot run a step for real, stop and report what remains.
```

`LLM-CONFIG-PROMPT.md` deliberately ends with a stop after `cve.toml` validates;
the wrapper above explicitly tells the agent to continue. If a model follows the
stop literally, send the remaining steps as a follow-up in the same session.

This is possible, not automatic:

- The harness needs file access, a terminal, and web/GitHub search. A chat-only
  model can do the research but cannot run `cve-casefile new` or the lab.
- Verification requires a real environment. If the agent cannot run Docker,
  OrbStack, or the PoC, it must leave the case as `Draft — unverified` and say so.
- Review `cve.toml` and the generated README before publishing. The model can
  still pick a fork, miss a backport fix commit, or overstate a result.

## Quick start

Requires Rust 1.85 or newer.

```bash
# Try it from source
cargo run -- new examples/CVE-2025-68613.toml

# Or install the binary locally
cargo install --path .
cve-casefile new examples/CVE-2025-68613.toml
```

That creates a directory named after the CVE and product (for n8n:
`n8n-CVE-2025-68613-exploit/`) containing:

```text
n8n-CVE-2025-68613-exploit/
├── README.md              # short draft; the LLM completes it in place
├── LLM-PROMPT.md          # handoff prompt for your own harness and model
├── LLM-VERIFY-PROMPT.md   # post-verification prompt; fill results, then run
├── CHECKLIST.md           # verification and publishing checks
├── GITHUB.md              # repository description, topics, homepage, gh commands
├── cve.json               # machine-readable metadata
├── cve.toml               # config copy for reproducibility
├── assets/
│   └── demo.svg           # optional animated terminal demo (model-created)
└── evidence/
    ├── README.md          # advisory, commit stats, changed files, test hints
    ├── advisory.json      # raw OSV record (GitHub advisory preferred)
    ├── commits/
    │   └── 08f3320.patch
    └── source/            # changed + advisory-referenced source at fix commit
        └── 08f3320/
            └── src/...
```

The tool does not call a model. `LLM-PROMPT.md` is the bridge: open the
generated folder in your favourite harness, tell it to follow the prompt, and
let the model write the completed analysis directly into `README.md`.

Useful options:

```bash
# start from only a CVE/GHSA/URL (generates a seed config + research prompt)
cve-casefile init CVE-2026-140097

# choose the output directory
cve-casefile new examples/CVE-2025-68613.toml --out ../my-writeup

# regenerate from the config without network access
cve-casefile new examples/CVE-2025-68613.toml --offline --force

# print the GitHub quick wins for an existing config or generated case file
cve-casefile github ../my-writeup
cve-casefile github examples/CVE-2025-68613.toml

cve-casefile --help
```

Generated samples are checked in at
[`examples/generated/n8n-CVE-2025-68613-exploit/`](examples/generated/n8n-CVE-2025-68613-exploit/)
and
[`examples/generated/etherpad-CVE-2026-114516-exploit/`](examples/generated/etherpad-CVE-2026-114516-exploit/).

## Let your own LLM write the analysis

`cve-casefile` gives you a complete **LLM handoff** instead of locking you into
a provider SDK. Pick whichever harness and model you already trust — Claude
Code, OpenCode, Codex, Cursor, a local model, or anything that can read files
and write Markdown.

### 1. Generate the case file

If you only have a CVE/GHSA identifier, run `cve-casefile init <id>` first and
complete the seed `cve.toml` with `LLM-CONFIG-PROMPT.md` as shown above. Then:

```bash
cve-casefile new examples/CVE-2025-68613.toml
```

The output now includes:

- `LLM-PROMPT.md` — the task brief, guardrails, and file map for the model
- `LLM-VERIFY-PROMPT.md` — the post-verification prompt (fill the results block, then run it)
- `README.md` — the short document the model is asked to complete in place
- `evidence/advisory.json` — the OSV advisory record (GitHub advisory preferred)
- `evidence/commits/*.patch` — the raw fix diff
- `evidence/source/` — changed files plus paths referenced by the advisory, at the fix commit
- `evidence/README.md` — a human-readable evidence map with test hints

The README the model writes is deliberately short: **Summary → Affected
Versions → Requirements → Proof of Concept → Demo → Expected Output**, then the
supporting sections. The old long, table-heavy draft is gone.

### 2. Give the prompt to your harness

Open the generated folder in a coding harness and say:

```text
Read LLM-PROMPT.md in full and follow it. Write the completed analysis directly into README.md. Do the magic.
```

If you are using a chat model instead, give it `LLM-PROMPT.md`, `README.md`, and
the files under `evidence/`.

### 3. Review the result

The prompt tells the model to:

- write only `README.md`, plus an optional `assets/demo.svg` or `assets/demo.gif`,
- use `advisory.json`, the patches, and `evidence/source/` as its primary
  sources,
- keep the top in this order: **Summary, Affected Versions, Requirements, Proof
  of Concept, Demo, Expected Output**,
- keep the whole README short (roughly 500–900 words of prose),
- create an animated terminal demo after the Proof of Concept (command +
  expected output) and embed it in `## Demo`,
- keep the status line as **Draft — LLM-assisted; unverified**,
- mark anything it cannot support as `TODO: Unverified — ...`,
- preserve credit to the original reporter and maintainers.

The model is the writer, not the verification. After it finishes, run the PoC in
a lab, fill in the **Your results** block in `LLM-VERIFY-PROMPT.md`, and ask
your harness to run that prompt. It records the tested image, request, status,
and date in `README.md` without overclaiming. Then complete
[`CHECKLIST.md`](templates/CHECKLIST.md). See
[`docs/LLM-HANDOFF.md`](docs/LLM-HANDOFF.md) for the longer guide.

## The config file

The config is a small TOML file. Only `id`, `product`, and `repo` are required.

```toml
id = "CVE-2025-68613"
product = "n8n"
repo = "n8n-io/n8n"
advisory = "GHSA-v98v-ff95-f3cp"
fix_commits = ["08f332015153decdda3c37ad4fcb9f7ba13a7c79"]
```

A fuller example, with the human-written and SEO fields:

```toml
id = "CVE-2025-68613"
product = "n8n"
repo = "n8n-io/n8n"
advisory = "GHSA-v98v-ff95-f3cp"
fix_commits = ["08f332015153decdda3c37ad4fcb9f7ba13a7c79"]

title = "n8n — CVE-2025-68613: Remote Code Execution via Expression Injection"
type = "Remote Code Execution via Expression Injection"
affected = "n8n starting at 0.211.0 and prior to 1.120.4, 1.121.1, and 1.122.0"
patched = "1.120.4, 1.121.1, 1.122.0"
requirements = [
  "Authenticated access to n8n",
  "Permission to create or edit workflows",
]
author = "William Ogou"
blog = "https://blog.ogwilliam.com/post/n8n-rce-vulnerability-cve-2025-68613"

# Optional lab block; copied into README.md's "## Reproduction" section.
repro = """
**Lab environment:** n8n 1.121.0.
Use a loopback-only lab and a throwaway admin password.
"""

# Optional GitHub / SEO fields
description = "Override the GitHub repository description (max 350 chars)."
topics = ["workflow-automation"]
cwe = ["CWE-913"]
repo_name = "n8n-CVE-2025-68613-exploit"
```

`repro` is optional; `environment` is accepted as an alias. Both are copied into
the README's `## Reproduction` section. Fields left out become clearly marked
TODOs in `README.md`. That is intentional: affected versions, requirements, and
vulnerability classification should come from a human reading the advisory, not
from a heuristic.

### What gets filled automatically

| Source | Data |
|---|---|
| OSV API (`osv.dev`) | Summary, details, CWE, CVSS vector, advisory references, published date |
| GitHub commit patch (`.patch`) | Changed files, line counts, author, date, subject, raw patch |
| Git source snapshot (`raw.githubusercontent.com`) | Changed files plus paths referenced by the advisory, at the fix commit |
| Evidence index | Source/test/lockfile grouping, added test names as reading hints |
| LLM handoff | `LLM-PROMPT.md` (draft README + optional animated demo) and `LLM-VERIFY-PROMPT.md` (post-verification) |
| SEO helpers | Repository description, normalized topics, homepage, `gh` commands |

The tool uses unauthenticated public endpoints only (OSV, GitHub's `.patch`
endpoint, and `raw.githubusercontent.com`). It never needs a GitHub token or a
model API key.

## What makes it useful

- **One source of truth** — advisory, fix commit, and changed files are linked
  from the case file instead of copied into a chat message.
- **Short, scannable drafts** — the README starts with Summary, Affected
  Versions, Requirements, and Proof of Concept; the deeper sections stay below.
- **Trust by default** — attribution language, verification checklist, and an
  explicit draft status are generated with every case file.
- **Bring your own LLM** — `LLM-PROMPT.md` writes the draft into `README.md` and
  can add an animated terminal demo; `LLM-VERIFY-PROMPT.md` records the lab
  result after a human actually runs the PoC.
- **GitHub-ready metadata** — a `GITHUB.md` with repository description,
  topics, homepage, social-preview notes, and copy-paste `gh` commands.
- **No lock-in** — everything is plain Markdown, TOML, JSON, patch, and source
  files. No model API key is stored or required by this tool.

## SEO and GitHub quick wins

The goal is discoverability without keyword stuffing. The generated output
follows the few things GitHub search and humans actually reward:

- **Name** — product, CVE ID, and `exploit` create a searchable repo name:
  `n8n-CVE-2025-68613-exploit`.
- **Description** — one factual line under 350 characters with the CVE ID,
  product, vulnerability class, and patched versions.
- **Topics** — a tight set: `cve`, `cve-2025-68613`, `n8n`, `rce`,
  `expression-injection`, `poc`, `exploit`, `vulnerability`, and a few more.
- **First screen** — H1, Summary, Affected Versions, Requirements, Proof of
  Concept, then a small Demo. No `At a glance` wall, no table of contents.
- **Structure** — stable headings (`Summary`, `Affected Versions`,
  `Requirements`, `Proof of Concept`, `Demo`, `Expected Output`, `Root Cause`,
  `Verification`, `Impact`, `Remediation`, `References`) so readers can scan and
  search engines can understand the page.
- **Social preview** — a 1280×640 screenshot suggestion and README alt-text
  reminder.
- **No fake metadata** — no JSON-LD or meta tags in Markdown; `cve.json` holds
  structured data for tooling.

Every generated case file includes `GITHUB.md` with these settings, plus
`gh repo create` and `gh repo edit` commands.

For this repository's own copy-paste description and topics, see
[`GITHUB_SETUP.md`](GITHUB_SETUP.md).

## Template repository

The [`cve-casefile-template/`](cve-casefile-template/) directory is a
standalone GitHub template repository for public CVE case files. It contains
the README skeleton, checklist, config example, GitHub metadata guide, and a
minimal validation workflow.

To publish it as a template:

```bash
cd cve-casefile-template
git init
git add .
git commit -m "Initial CVE casefile template"
gh repo create cve-casefile-template --public --source . --push
gh repo edit --add-topic cve --add-topic security --add-topic vulnerability --add-topic template --add-topic github-template
```

Then enable **Settings → General → Template repository** on GitHub.

## How it works

0. Optional: `init <CVE|GHSA|URL>` prefetches OSV data and writes a seed
   `cve.toml` plus `LLM-CONFIG-PROMPT.md`; the user's harness completes the
   research fields.
1. Read the config and validate IDs, repository names, and commit SHAs.
2. Fetch the OSV record (GitHub advisory preferred) and the fix commit `.patch` files.
3. Parse commit metadata, file categories, and test names.
4. Extract repo paths named in the advisory and fetch those files plus the changed
   files at the fix commit.
5. Render the short `README.md`, `LLM-PROMPT.md`, `LLM-VERIFY-PROMPT.md`,
   `CHECKLIST.md`, `GITHUB.md`, `cve.json`, and `evidence/`.
6. Stop. Your harness and model complete `README.md` and the optional terminal
   demo; a human reproduces and verifies the PoC, records the result with
   `LLM-VERIFY-PROMPT.md`, then publishes.

Network failures are warnings rather than hard failures, so `--offline` works
and a draft can still be generated from the config alone.

## Safety and responsible use

Use this tool only for vulnerabilities with a **public advisory and an available
fix**. Do not publish zero-days, test third-party systems, or ship destructive
payloads. Keep proofs of concept minimal, non-destructive, and inside a lab you
own or are explicitly authorized to test. Follow the vendor's disclosure policy
and applicable law.

LLM-written content is a draft, not evidence. Treat every claim it makes as
unverified until you have checked it against `evidence/` and run the PoC
yourself. The generated `CHECKLIST.md` covers the essentials before publishing.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run -- new examples/CVE-2025-68613.toml --out /tmp/cve-casefile-demo
```

The crate forbids `unsafe`. The public library modules are under `src/`; the
CLI lives in `src/cli.rs`. Templates are embedded at compile time from
`templates/`.

## Roadmap

- `discover` — watch OSV for advisories with small fix commits and added tests
- `verify` — a structured helper that records images, requests, statuses, and
  dates without requiring the user to edit Markdown by hand
- `validate` — check a generated case file for leftover TODOs and missing links
- Docker-based verification harness for vulnerable vs patched runs

## Contributing

Issues and focused pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

MIT. See [LICENSE](LICENSE).
