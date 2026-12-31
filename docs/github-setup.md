# GitHub repository setup (maintainer note)

Copy these settings into the repository's **About** panel. They are the fields
GitHub search and repository pages actually use.

## `provefinch`

**Description**

```text
provefinch: Rust CLI that starts from a CVE ID or advisory URL, turns it into a short, evidence-backed case file with an animated demo, LLM drafting/verification prompts, patch/source evidence, and GitHub metadata.
```

**Topics**

```text
cve
provefinch
rust
cli
security
security-advisory
vulnerability
github-template
case-file
documentation
```

**Website**

Link your blog post or the generated sample case file.

**Other quick wins**

- Pin the repository on your GitHub profile after publishing a real case file.
- Enable GitHub private vulnerability reporting (Security → Advisories).
- Add a 1280×640 social preview image that shows the CLI name and a sample
  generated file tree.
- Release `v0.1.0` so the Releases page and tags become crawlable entry points.

## `provefinch-template`

**Description**

```text
GitHub template for public CVE case files: advisory, fix evidence, remediation checklist, version table, and GitHub metadata.
```

**Topics**

```text
cve
provefinch
github-template
template
security
security-advisory
vulnerability
case-file
documentation
```

Enable **Settings → General → Template repository** after pushing the
standalone `provefinch-template` repository.
