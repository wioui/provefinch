# Publishing checklist — {{CVE_ID}}

Run through this list before making the case file public. A fast "first" is worth less than a wrong claim, an unverified payload, or a missing credit.

- [ ] The advisory is public and a fixed version exists.
- [ ] README.md is short and starts with Summary, Affected Versions, Requirements, Proof of Concept, Demo, Expected Output.
- [ ] If a demo animation exists, it shows the PoC command and is clearly labelled as expected output.
- [ ] The PoC was executed against a vulnerable version.
- [ ] The same PoC was executed against the patched version and is blocked.
- [ ] Affected and patched versions match the vendor's advisory.
- [ ] Root cause matches the evidence in `evidence/`.
- [ ] If an LLM wrote or edited the README, every claim was checked against the evidence and the PoC was actually run.
- [ ] The original reporter and maintainers are credited; this is not presented as original discovery.
- [ ] No real secrets, tokens, PII, or internal hostnames appear in the README, screenshots, or payloads.
- [ ] The payload is non-destructive and was tested only on a lab you own or are authorized to test.
- [ ] Commit links use full SHAs or tags, not moving branches.
- [ ] SEO metadata is complete: description, topics, and homepage are set (see `GITHUB.md`).
- [ ] License chosen; add a `LICENSE` file if you want others to reuse the write-up or PoC.
- [ ] `evidence/source/` and `evidence/commits/` contain upstream code under the upstream project's licence, not yours. Keep its licence notice with them, or delete those folders before publishing.
- [ ] The status line in `README.md` is updated from unverified to reproduced or verified, with the name and date of who or what ran the proof of concept.
- [ ] Delete this file when ready (or keep it as a disclosure record).

*Generated with provefinch {{VERSION}}.*
