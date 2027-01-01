# GitHub quick wins — {{CVE_ID}}

These are the settings that make this case file discoverable. They are optional, but they are the highest-leverage five minutes after the content is verified.

## Repository name

`{{REPO_NAME}}`

## Description

> {{DESCRIPTION}}

## Topics

{{TOPIC_LIST}}

## Homepage

{{HOMEPAGE}}

## Create and configure the repository

```bash
git init
git add .
git commit -m "Add {{CVE_ID}} case file"
{{GH_COMMANDS}}
```

## Social preview

- Use a 1280×640 screenshot or image with the CVE ID, product, and patched status visible in the top third.
- Set the alt text when the image is embedded in the README: `{{SOCIAL_ALT}}`.
- GitHub does not have an alt-text field for the uploaded social preview image; include the alt text in the README instead.

## Status

- [ ] Repository description matches the verified behavior and topics are set.
- [ ] Homepage/website is set only if the user supplied a write-up URL.
- [ ] Social preview is uploaded if prepared.
- [ ] `pending human review` remains in the README status until a person reviews the lab run.

*Generated with provefinch {{VERSION}}.*
