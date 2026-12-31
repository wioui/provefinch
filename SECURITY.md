# Security policy

## Reporting a vulnerability in provefinch

Please do not open a public issue for a security problem in provefinch. Use GitHub's private vulnerability reporting: open the **Security** tab of this repository and choose **Report a vulnerability**.

Include the version or commit, a minimal reproduction, the impact, and a suggested fix if you have one. We aim to reply within 7 days.

## What provefinch does

provefinch downloads public data over HTTPS: advisory records from `api.osv.dev`, fix-commit patches from `github.com`, and source files at the fix commit from `raw.githubusercontent.com`. It writes them, with prompts, into a local folder. The provefinch binary never runs what it downloads.

The prompts it writes are meant for an AI agent that can read files and often run commands. That is the main risk: advisories, patches, file names and web pages come from third parties and may contain instructions aimed at the agent. The prompts tell the agent to treat that material as data and not to run the proof of concept. No prompt reliably stops every model from following injected text, so run proofs of concept only under the Lab rules in the README.

## In scope

- Files written outside the output folder (path traversal, symbolic links)
- Overwriting or deleting files the user did not ask provefinch to touch
- Third-party text placed in the instruction part of a generated prompt, for example through file names
- Requests sent to hosts other than the three above, or to URLs an attacker controls
- Unsafe parsing of downloaded data

## Out of scope

- Vulnerabilities in the products a case file documents. Report those to the vendor, following its disclosure policy.
- A model that follows injected instructions despite the untrusted-input rule. Tell us if you find a prompt change that helps, but the Lab rules are the control.
- Case files published by other people. Contact the owner of that repository.

## Concerns about content in this repository

If you think something in this repository is harmful, open an issue or a private report and we will look at it.
