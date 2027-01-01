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
case-file
documentation
```

**Website**

```text
https://wioui.github.io/provefinch/
```

**Other quick wins**

- Pin the repository on your GitHub profile after publishing a real case file.
- Enable GitHub private vulnerability reporting (Security → Advisories).
- Add a 1280×640 social preview image that shows the CLI name and a sample
  generated file tree.
- Allow only the actions CI uses (Settings → Actions → General), each with `@*`:
  `actions/checkout@*`, `dtolnay/rust-toolchain@*`, `Swatinem/rust-cache@*`.
  Without `@*`, CI fails at startup. Workflows still pin each one to a commit.
- Release `v0.1.2` so the Releases page and tags become crawlable entry points.

## Landing page

GitHub Pages serves the `docs/` folder at <https://wioui.github.io/provefinch/>.
Turn it on once in **Settings → Pages**: deploy from a branch, `main`, `/docs`.
Every push to `main` then updates the page. Everything in `docs/` is public.

- Page: `docs/index.html`, `docs/site.css` and the scripts next to them.
- Animation: edit `tools/site/hero_gen.py`, then run
  `python3 tools/site/build_hero.py`. Do not edit between the `<!--HERO-->`
  markers in `docs/index.html`. The timing is in `docs/hero.js`.
- README animation: `docs/assets/film.gif` is recorded from that animation. After a
  change to it, run `python3 tools/site/record_film.py` (needs Chrome and Pillow).
- Social image: `docs/og.png`, made from `tools/site/og.html`.
