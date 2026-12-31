# LLM handoff: let your own model write the analysis

`cve-casefile` is provider-agnostic. It does not call a model, store an API key,
or ship a provider-specific integration. It turns the evidence preparation into
a small, explicit **LLM handoff** package:

```text
<case>/
├── README.md              # short draft to complete in place
├── LLM-PROMPT.md          # task, rules, file map, output contract
├── LLM-VERIFY-PROMPT.md   # post-verification prompt (fill the results first)
├── CHECKLIST.md           # human verification and publication gate
├── GITHUB.md              # repository metadata quick wins
├── cve.json               # machine-readable record
├── cve.toml               # reproducible config
├── assets/
│   └── demo.svg           # optional animated terminal demo (created by the model)
└── evidence/
    ├── README.md          # advisory, commits, test hints, links
    ├── advisory.json      # raw OSV record (GitHub advisory preferred)
    ├── commits/           # raw fix patches
    └── source/            # changed files + advisory-referenced source at the fix commit
```

## 0. Start from only a CVE ID or advisory

```bash
cve-casefile init CVE-2026-140097
# or: cve-casefile init GHSA-p4f5-76q4-ffq7
# or: cve-casefile init https://github.com/vitejs/vite/security/advisories/GHSA-p4f5-76q4-ffq7
```

`init` creates a seed folder:

```text
CVE-2026-140097/
├── cve.toml              # prefilled from OSV where possible; TODO fields remain
├── LLM-CONFIG-PROMPT.md  # prompt for your harness to research and fill cve.toml
└── seed-osv.json         # optional raw OSV record
```

Open that folder in your harness and say:

```text
Read LLM-CONFIG-PROMPT.md in full, research the missing fields, and complete cve.toml. Do the magic.
```

The model fills `product`, `repo`, `fix_commits`, `title`, `type`,
`description`, `affected`, `patched`, `requirements`, optional `repro`, and
related fields. It must verify prefilled OSV values rather than trusting them.
Once `cve.toml` is valid, run `cve-casefile new cve.toml`.

If OSV has no record, `init` still works without `--offline`; `seed-osv.json`
is simply absent and the prompt tells the model to find the advisory with its
own search.

### One-session chaining (optional)

A capable coding harness can run the whole chain in the same session. After
`init`, give it this wrapper:

```text
Read LLM-CONFIG-PROMPT.md in full and complete cve.toml. Then run `cve-casefile new cve.toml --out ../case-output`, open that generated folder, read its LLM-PROMPT.md, and complete README.md. If Docker/OrbStack is available, run the PoC, record the real results in LLM-VERIFY-PROMPT.md, and follow that prompt too. Never invent verification results: if you cannot run a step for real, stop and report what remains.
```

This works because every handoff is a file in the workspace. It requires file
read/write, terminal, and search; lab verification additionally requires
Docker/OrbStack or an equivalent environment. `LLM-CONFIG-PROMPT.md` ends with
a deliberate stop after `cve.toml` validates, so the wrapper is what tells the
agent to continue; a model that follows the stop literally can be given the
remaining steps as a follow-up in the same session.

Keep the human gate: review `cve.toml`, the generated README, and any claimed
verification before publishing. If the agent cannot run the PoC, the case stays
`Draft — unverified`.

## 1. Generate the case file

```bash
cve-casefile new examples/etherpad-CVE-2026-114516.toml
```

`--offline` still generates the prompts and the evidence from the local config,
but it cannot fetch advisory JSON, patches, or source snapshots.

`cve.toml` can carry an optional `repro` block (TOML multiline string) with the
lab environment, image tags, and run commands. It is copied into the README's
Reproduction section.

## 2. Use any harness

Open the generated directory in a coding harness that can read files and write
Markdown, such as Claude Code, OpenCode, Codex, Cursor, or a local agent.
Then tell it:

```text
Read LLM-PROMPT.md in full and follow it. Write the completed analysis directly into README.md. Do the magic.
```

### Chat-only model

If your model cannot read files, give it:

1. `LLM-PROMPT.md`
2. `README.md`
3. `evidence/README.md`
4. `evidence/advisory.json`
5. Every file under `evidence/commits/` and `evidence/source/`

Then ask it to return the complete updated `README.md`. Copy that text over the
local file yourself.

## What the prompt asks the model to do

- Keep the README **short** (about 500–900 words of prose).
- Keep this top section order: **Summary → Affected Versions → Requirements →
  Proof of Concept → Demo → Expected Output**.
- Fill the remaining sections concisely: Reproduction, Root Cause, Verification,
  Impact, Detection, Remediation, References, Credits.
- Create an animated terminal demo at `assets/demo.svg` (preferred) or
  `assets/demo.gif`, showing the PoC command and expected output. Embed it in
  the Demo section.
- Write the result directly into `README.md`.
- Keep the status as `Draft — LLM-assisted; unverified`.
- Mark unsupported claims as `TODO: Unverified — ...` rather than guessing.
- Credit the original reporter and maintainers.
- Stay non-destructive and public-advisory-only.
- Edit only `README.md` and the optional `assets/demo.svg`/`demo.gif`.

The source files in `evidence/source/` contain the changed files at the **fix
commit** plus repository paths named in the advisory (the sanitizer, route
registration, tests, etc.). The patch in `evidence/commits/` contains the
before/after lines. If the model needs a file that is not present, the prompt
requires it to say so instead of inventing code.

## 3. Verify before publishing

An LLM draft is not a verified exploit. At minimum:

1. Read every claim against `evidence/advisory.json` and the patch.
2. Check every path, line number, and commit SHA.
3. Reproduce the issue in a local lab against an affected version.
4. Run the same PoC against a fixed version and record the difference.
5. Open `LLM-VERIFY-PROMPT.md`, fill in the **Your results** block with the
   status codes, image tags, commands, and date, and give it to your harness:

```text
Read LLM-VERIFY-PROMPT.md in full and follow it. Record the verification results in README.md.
```

That prompt updates only `README.md`: it records the tested images, request,
status, and date, adjusts the draft/verified status, and keeps unverified claims
clearly marked. It never turns an untested step into a verified one.

## Model and provider choice

There is nothing to configure in `cve-casefile`:

- Use any hosted model you already pay for.
- Use a local model with a file-reading harness.
- Use different models for drafting and review.
- Keep your keys and prompts inside the harness you already trust.

This keeps the tool small and auditable. It also means you are never locked
into a provider's API changes.

## Re-running the LLM step

If you regenerate the case file with `--force`, `README.md` will be overwritten
by the draft again. Save or commit any manual analysis before regenerating.

If you only want to refresh the evidence and prompt without touching the target
repository, use a fresh `--out` directory:

```bash
cve-casefile new cve.toml --out /tmp/cve-case-review
```
