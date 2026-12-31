# Publishing a case file

A generated case folder is ready to become a public GitHub repository once its
contents have been reviewed and the proof of concept has been run in a lab
following the [lab rules](LLM-HANDOFF.md#lab-rules).

## Before you publish

1. Complete [`CHECKLIST.md`](../templates/CHECKLIST.md) for the case. It covers
   the status line, every claim and link, the lab result, and credit to the
   people who found and fixed the flaw.
2. Keep the README status at `Status: unverified · draft written with an agent`
   unless a lab run supports a stronger state. `reproduced` and `verified` are
   claims by the author; provefinch does not check who ran the proof of concept.
3. Keep source files under the upstream project's licence, with its notice.
   If you copied source or patches into `evidence/`, keep
   `evidence/THIRD-PARTY.md` (or the notice for the files present). To link to
   GitHub instead of copying files, regenerate with `--no-source-snapshot`.
4. Remove anything that is not plain text. A case file contains no binaries,
   archives, or package-install steps.

## Repository name and metadata

The default repository name is
`<product>-<CVE>-exploit-provefinch`. Set `repo_name` in `cve.toml` to choose
another name.

Print the repository metadata and suggested commands for a config or a
generated folder:

```bash
provefinch github path/to/case-folder
```

This prints the repository name, description, topics, homepage, and
copy-paste `git` and `gh` commands. The same details are in the case folder's
`GITHUB.md`.

## Create the repository

```bash
cd path/to/case-folder
git init
git add .
git commit -m "Add CVE-2025-0001 case file"
gh repo create product-CVE-2025-0001-exploit-provefinch --public --source . --push
```

Then set the description and topics from `GITHUB.md`:

```bash
gh repo edit --description "CVE-2025-0001: ..." --add-topic cve --add-topic exploit --add-topic provefinch
```

## After the repository exists

- Add a 1280×640 social preview image that shows the CVE ID, product, and
  patched status in its top third. Put the same alt text in the README image.
- Check that `SECURITY.md` explains how to report a problem with the case file.
- Enable GitHub private vulnerability reporting under **Security → Advisories**
  if you want reports through GitHub.
- Credit the original reporter and the maintainers of the fix.
- If the README says the file is unverified, say so plainly. A proof of concept
  that fails does not prove a system is safe; upgrading to the patched version
  is the fix.
