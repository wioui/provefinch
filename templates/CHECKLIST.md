# Publishing checklist — {{CVE_ID}}

Run through this list before making the case file public. A fast "first" is worth less than a wrong claim, an unverified payload, or a missing credit.

- [ ] The advisory is public and a fixed version exists.
- [ ] README.md is short and starts with Summary, Affected Versions, Requirements, Proof of Concept, Demo, Expected Output.
- [ ] The PoC was executed against a vulnerable version. The same PoC was executed against the patched version and blocked.
- [ ] README claims match the observed output, including any discrepancy with the advisory (for example, 0-byte truncation instead of diff content).
- [ ] If a demo animation exists, it was regenerated from the lab result, shows the actual PoC command and observed output, and is labelled accurately for the review state.
- [ ] Affected and patched versions match the vendor's advisory.
- [ ] Root cause matches the evidence in `evidence/`.
- [ ] If an LLM wrote or edited the README, every claim was checked against the evidence and the PoC was actually run.
- [ ] The original reporter and maintainers are credited; this is not presented as original discovery.
- [ ] No real secrets, tokens, PII, or internal hostnames appear in the README, screenshots, or payloads.
- [ ] The payload is non-destructive and was tested only on a lab you own or are authorized to test.
- [ ] Commit links use full SHAs or tags, not moving branches.
- [ ] SEO metadata: description matches the verified behavior and topics are set; homepage is set only if the user supplied one (see `GITHUB.md`).
- [ ] License chosen by the user; add a `LICENSE` file only if they want others to reuse the write-up or PoC.
- [ ] `evidence/source/` and `evidence/commits/` are kept with README links intact, and `THIRD-PARTY-NOTICES.md` at the repository root has the upstream licence text and source URLs (do not delete the evidence folders).
- [ ] The public copy is outside the private `cve-cases` repository and contains only `README.md`, `THIRD-PARTY-NOTICES.md`, `cve.json`, `cve.toml`, `assets/`, and `evidence/`.
- [ ] Working files removed from the public copy and its history: `CHECKLIST.md`, `GITHUB.md`, `LLM-PROMPT.md`, `LLM-VERIFY-PROMPT.md`, `SECURITY.md`.
- [ ] The README footer is only `*Generated with [provefinch](https://github.com/wioui/provefinch).*` and no README links point to removed files.
- [ ] `pending human review` remains in the README status and Verification until a person reviews the lab result.
- [ ] Public commits use the user's git identity and contain no Claude/AI attribution.

*Generated with provefinch {{VERSION}}.*
