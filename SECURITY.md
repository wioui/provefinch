# Security policy

## Reporting a vulnerability in cve-casefile

Please do not open a public issue for security problems in this tool. Use
GitHub's private vulnerability reporting: open the repository's **Security** tab
and choose **Report a vulnerability**.

Include:

- the affected version or commit,
- a minimal reproduction,
- the security impact, and
- any suggested fix, if you have one.

This policy covers vulnerabilities in the `cve-casefile` tool itself. It does
not cover the third-party CVEs that the tool documents. If you are reporting a
new vulnerability in another product, follow that vendor's disclosure process.

## Scope

The tool reads public OSV records and public GitHub commit patches, and writes
local files. It does not execute fetched content. Reports about dependency
confusion, unsafe deserialization, path traversal in generated paths, or
template injection are welcome.

Please allow a reasonable amount of time for a response before any public
disclosure.
