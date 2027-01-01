# Publishing a case file

A generated case folder is ready to become a public GitHub repository once its
contents have been reviewed and the proof of concept has been run in a lab
following the [lab rules](LLM-HANDOFF.md#lab-rules). Never publish the private
`cve-cases` repository: copy one case outside it and make a separate repository.

## Before you publish

1. Complete [`CHECKLIST.md`](../templates/CHECKLIST.md) for the case. It covers
   the status line, every claim and link, the lab result, and credit to the
   people who found and fixed the flaw.
2. Keep the README status at `Status: unverified · draft written with an agent`
   unless a lab run supports a stronger state. When an agent ran the lab and no
   person has reviewed it yet, keep `pending human review` in the status line
   and Verification section. Do not claim human review or verification until a
   person has reviewed the run. `reproduced` and `verified` are claims by the
   author; provefinch does not check who ran the proof of concept.
3. Match README claims to the observed lab result. If the lab output differs
   from the advisory wording (for example, a 0-byte file truncation instead of
   diff content), record the discrepancy in Summary, Expected Output and
   Verification instead of repeating the advisory claim.
4. Regenerate `assets/demo.svg` (or `assets/demo.gif`) from the verified lab
   result before publishing. It must show the actual PoC command, including
   login/CSRF steps where required, and the observed vulnerable and patched
   outputs. Label agent-run output `LAB-VERIFIED BY AGENT · HUMAN REVIEW PENDING`
   and remove pre-verification "expected"/"unverified" labels or mismatch notes.
   Keep the asset self-contained and under about 80 KB.
5. Keep source files under the upstream project's licence, with its notice. Keep
   `evidence/source/` and `evidence/commits/` in the public copy because README
   links reference them; do not delete those folders to avoid licence work. Add
   `THIRD-PARTY-NOTICES.md` at the repository root with the exact upstream
   licence text(s) and source repository URLs, and keep `evidence/THIRD-PARTY.md`
   if present. To link to GitHub instead of copying files, generate the case
   with `--no-source-snapshot` in the first place.
6. Ask the user whether to add a `LICENSE` file and whether they have a homepage
   URL. Add `LICENSE` only if they want downstream reuse; set the repository
   homepage only if they supply a write-up URL. Remove anything that is not
   plain text. A case file contains no binaries, archives, or package-install
   steps.
7. Remove links to working files that will not be published. The public README
   footer must only be:

   ```markdown
   *Generated with [provefinch](https://github.com/wioui/provefinch).*
   ```

## Public repository contents

A public release contains only:

- `README.md`
- `THIRD-PARTY-NOTICES.md`
- `cve.json`
- `cve.toml`
- `assets/` (`demo.svg` or `demo.gif`)
- `evidence/`

Remove these working files from the public copy and from its git history:

- `CHECKLIST.md`
- `GITHUB.md`
- `LLM-PROMPT.md`
- `LLM-VERIFY-PROMPT.md`
- `SECURITY.md`

Also remove README references and links to those files, including the status
line mention of `CHECKLIST.md`, the Verification links to
`LLM-VERIFY-PROMPT.md`, and the footer links to `LLM-PROMPT.md`,
`LLM-VERIFY-PROMPT.md` and `GITHUB.md`.

## Repository name and metadata

The default repository name is `<product>-<CVE>-exploit-provefinch`. Set
`repo_name` in `cve.toml` to choose another name.

Use the case's `GITHUB.md` (a working file; do not publish it) or:

```bash
provefinch github path/to/case-folder
```

Update the description to match the verified behavior rather than stale
advisory wording, set the topics, and set the homepage only if the user supplied
one. The generated `gh repo edit` command must name the repository as
`OWNER/REPO`:

```bash
gh repo edit <owner>/<repo> --description "CVE-2025-0001: ..." --add-topic cve --add-topic exploit --add-topic provefinch
```

## Copy outside the private repository

```bash
mkdir -p ~/Documents/DEV/public-cases
cp -R ~/Documents/DEV/cve-cases/case-output/CVE-2025-0001 \
  ~/Documents/DEV/public-cases/product-CVE-2025-0001-exploit-provefinch
cd ~/Documents/DEV/public-cases/product-CVE-2025-0001-exploit-provefinch
pwd
```

Confirm `pwd` is not inside `cve-cases`. Remove the working files listed above
from this copy, fix README links, and apply the `THIRD-PARTY-NOTICES.md` and
footer rules before committing.

## Create the repository

Use your own git identity and do not add Claude/AI attribution trailers or
"Generated with" lines to commits, PRs, branch names or messages.

```bash
git init -b main
git add -A
git commit -m "Add CVE-2025-0001 case file"
gh repo create product-CVE-2025-0001-exploit-provefinch \
  --public \
  --source . \
  --push \
  --description 'CVE-2025-0001: ...'
gh repo edit <owner>/product-CVE-2025-0001-exploit-provefinch \
  --description 'CVE-2025-0001: ...' \
  --add-topic cve --add-topic exploit --add-topic provefinch
```

## Cleaning up published history

If working files were pushed by mistake, remove them from the copy, rewrite the
commit and force-push:

```bash
git rm CHECKLIST.md GITHUB.md LLM-PROMPT.md LLM-VERIFY-PROMPT.md SECURITY.md
git add -A
git commit --amend --no-edit
git push --force-with-lease origin main
```

The branch history no longer contains those files. GitHub may still serve an old
commit SHA as a dangling cached commit if someone requests that SHA directly. To
guarantee a full purge, delete and recreate the repository (a fresh public repo
has no old objects) and reapply its metadata, or ask GitHub support to purge the
old object. Never rewrite history of a repository you do not own.

## After the repository exists

- Add a 1280×640 social preview image that shows the CVE ID, product, and
  patched status in its top third. Put the same alt text in the README image.
- Check that the README renders, the footer has only the provefinch link, and no
  links point to removed working files.
- Credit the original reporter and the maintainers of the fix.
- If the README says the file is unverified or pending human review, say so
  plainly. A proof of concept that fails does not prove a system is safe;
  upgrading to the patched version is the fix.
