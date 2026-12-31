# {{TITLE}}

{{BADGES}}

> **Status:** unverified · draft written with an agent. Complete [CHECKLIST.md](CHECKLIST.md) before publishing.  
> **CVE:** [{{CVE_ID}}]({{CVE_URL}}) · **Advisory:** [{{ADVISORY_LABEL}}]({{ADVISORY_URL}}) · **Fix:** {{FIX_COMMITS}}

> [!WARNING]
> **Public, patched vulnerability · lab use only.** This case file reproduces a public advisory that already has a fix. Only test systems you own or have written permission to test, in a lab copy rather than production. A proof of concept that fails does not mean a system is safe: upgrade to the patched version. The name of this repository is not proof of anything: read every command before you run it. This case file should contain no binaries and no package installs. "Verified" is the author's claim; provefinch does not check it. Provided as is, with no warranty. Not legal advice.
> Generated with [provefinch](https://github.com/wioui/provefinch) from public sources.

## Summary

{{SUMMARY}}

**CWE:** {{CWE}} · **CVSS:** {{CVSS}}

## Affected Versions

- **Vulnerable:** {{AFFECTED}}
- **Patched:** {{PATCHED}}

## Requirements

{{REQUIREMENTS}}

## Proof of Concept

<!-- The shortest request, command, or payload that demonstrates the issue. -->

```text
TODO: add the minimal proof of concept here.
```

## Demo

<!-- Animated terminal demo (GIF or animated SVG): assets/demo.svg. -->

## Expected Output

<!-- What the vulnerable version returns and what the patched version returns. -->

## Reproduction

{{REPRO}}

## Root Cause

<!-- 2–4 concise sentences: the vulnerable code path, the missing check, and the fix. -->

## Verification

provefinch does not check who ran a proof of concept. "Verified" in a case file is what its author says; the Verification section says who or what ran it.

<!-- Not run yet. After testing, update this section or use LLM-VERIFY-PROMPT.md. -->

## Impact

<!-- What can an attacker do, with what prerequisites? Keep it short. -->

## Detection

<!-- Logs, requests, or telemetry worth looking for. Keep it optional and concise. -->

## Remediation

- Upgrade to the patched version listed in the advisory.

## References

{{REFERENCES}}

## Credits

This is an independent reproduction of a public advisory. The original reporter and maintainers keep the credit; see the [advisory]({{ADVISORY_URL}}). Evidence: [evidence/README.md](evidence/README.md).

---

*Generated with provefinch {{VERSION}} from public advisory and commit evidence. [LLM prompt](LLM-PROMPT.md) · [Verification prompt](LLM-VERIFY-PROMPT.md) · [GitHub metadata](GITHUB.md) · [Evidence](evidence/README.md).*
