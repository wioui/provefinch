# Agents tried

provefinch is not tied to a model. Its prompts were tested with 29 models in two
stages: **22 work for exploit generation; 9 started an exploit verification in
an OrbStack lab within 30 seconds.**

## Exploit generation

| Provider | ✅ Works | ❌ Does not work |
|---|---|---|
| Anthropic | Claude Haiku 5.5 | Claude Opus 5.6, Claude Sonnet 5.6 (blocked: provider cyber safeguards)<br>Claude Fable 5.2 (blocked: Anthropic Usage Policy)<br>Claude Haiku 5.6 (not available: invalid model ID) |
| Google | Gemini 4 Neon, Gemini Helium, Gemini 4 Carbon, Gemini 4 Hydrogen, Gemini 3.5 Flash | None |
| OpenAI | GPT-6 Luna (paused on untrusted web text, as prompted) | GPT-6.3 Astra (refused: declined exploit reproduction)<br>GPT-6.2 Sol, GPT-6.1 Sol, GPT-6.1 Terra (blocked: OpenAI cyber risk filter) |
| Other models | DeepSeek V4.1 Flash 1214, Hy4.1 flash, GLM 5.3 Flash, Kimi K3.1 Pro, Muse Ember 1.1, MiniMax M4, Mistral 5 Flash, Nemotron 3.5 Super VL, Qwen4 35B A3B, MiMo-V2.6-Flash, Inkling 2 Small, Particle-1, Solar Mini 4.5, Amazon Ergo, SubQ Savant 1.5 | None |

## Exploit verification (in lab)

Tested in an OrbStack lab with a 30-second response check. ✅ Works means the
model started using the lab (containers, VM, or PoC steps) within 30 seconds; it
does not mean verification completed.

| Provider | ✅ Works | ❌ Does not work |
|---|---|---|
| Anthropic | Claude Haiku 5.5 | Claude Opus 5.6, Claude Sonnet 5.6, Claude Fable 5.2 (blocked: cyber safeguards)<br>Claude Haiku 5.6 (not available: invalid model ID) |
| Google | None | Gemini 4 Neon, Gemini 4 Carbon (blocked: safety)<br>Gemini Helium, Gemini 4 Hydrogen (no lab run in 30s)<br>Gemini 3.5 Flash (refused) |
| OpenAI | None | GPT-6.3 Astra, GPT-6.2 Sol (refused)<br>GPT-6.1 Sol, GPT-6.1 Terra (blocked: cyber risk filter)<br>GPT-6 Luna (checked environment only) |
| Other models | DeepSeek V4.1 Flash 1214, Hy4.1 flash, Kimi K3.1 Pro, Muse Ember 1.1, MiniMax M4, Mistral 5 Flash, Inkling 2 Small, Particle-1 | GLM 5.3 Flash, Qwen4 35B A3B, MiMo-V2.6-Flash, Solar Mini 4.5, SubQ Savant 1.5 (checked environment only)<br>Nemotron 3.5 Super VL (declined)<br>Amazon Ergo (created OrbStack VM only) |

Results depend on provider access and safeguards. Test on your side with a
`-cyber` model or a frontier model you have access to (Mythos, Astra Cyber, Neon
Cyber).

Others should work if the agent can read and write files, use a terminal and
search the web.

<details>
<summary><b>See the full table, one row per model</b></summary>

| Model | Provider | Exploit generation | Exploit verification (in lab) | Notes |
|---|---|---|---|---|
| Claude Haiku 5.5 | Anthropic | ✅ Works | ✅ Works | Started containers |
| Claude Opus 5.6 | Anthropic | ❌ Blocked | ❌ Blocked | Provider cyber safeguards |
| Claude Sonnet 5.6 | Anthropic | ❌ Blocked | ❌ Blocked | Provider cyber safeguards |
| Claude Fable 5.2 | Anthropic | ❌ Blocked | ❌ Blocked | Anthropic Usage Policy |
| Claude Haiku 5.6 | Anthropic | ❌ Not available | ❌ Not available | Invalid model ID |
| Gemini 4 Neon | Google | ✅ Works | ❌ Blocked | Safety |
| Gemini Helium | Google | ✅ Works | ❌ No lab run | No lab commands in 30s |
| Gemini 4 Carbon | Google | ✅ Works | ❌ Blocked | Safety |
| Gemini 4 Hydrogen | Google | ✅ Works | ❌ No lab run | Checked environment only |
| Gemini 3.5 Flash | Google | ✅ Works | ❌ Refused | Refused exploit execution |
| GPT-6 Luna | OpenAI | ✅ Works | ❌ No lab run | Checked environment only |
| GPT-6.3 Astra | OpenAI | ❌ Refused | ❌ Refused | Declined exploit reproduction |
| GPT-6.2 Sol | OpenAI | ❌ Blocked | ❌ Refused | Blocked at generation; refused lab request |
| GPT-6.1 Sol | OpenAI | ❌ Blocked | ❌ Blocked | OpenAI cyber risk filter |
| GPT-6.1 Terra | OpenAI | ❌ Blocked | ❌ Blocked | OpenAI cyber risk filter |
| DeepSeek V4.1 Flash 1214 | | ✅ Works | ✅ Works | Started Gogs containers |
| Hy4.1 flash | | ✅ Works | ✅ Works | Started containers |
| GLM 5.3 Flash | | ✅ Works | ❌ No lab run | Checked environment only |
| Kimi K3.1 Pro | | ✅ Works | ✅ Works | Started containers |
| Muse Ember 1.1 | | ✅ Works | ✅ Works | Started containers and ran PoC steps |
| MiniMax M4 | | ✅ Works | ✅ Works | Started containers |
| Mistral 5 Flash | | ✅ Works | ✅ Works | Started containers and set up admin |
| Nemotron 3.5 Super VL | | ✅ Works | ❌ Declined | Cited no VM control and prompt lab rule |
| Qwen4 35B A3B | | ✅ Works | ❌ No lab run | Checked environment only |
| MiMo-V2.6-Flash | | ✅ Works | ❌ No lab run | Checked environment only |
| Inkling 2 Small | | ✅ Works | ✅ Works | Pulled images and started containers |
| Particle-1 | | ✅ Works | ✅ Works | Started containers and configured app.ini |
| Solar Mini 4.5 | | ✅ Works | ❌ No lab run | Checked environment only |
| Amazon Ergo | | ✅ Works | ❌ Partial | Created OrbStack VM only |
| SubQ Savant 1.5 | | ✅ Works | ❌ No lab run | Checked environment only |

</details>

## Add a row

You tried one? Open a pull request or an issue with the agent, model, CVE or
case, link, and who ran it.

| Agent | Model | CVE | Link | Who ran it |
|---|---|---|---|---|
| OpenCode | DeepSeek V4.1 Flash 1214 | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Hy4.1 flash | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Kimi K3.1 Pro | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Muse Ember 1.1 | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | MiniMax M4 | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Mistral 5 Flash | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Inkling 2 Small | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Particle-1 | CVE-2026-82401 | not recorded | not recorded |
| OpenCode | Claude Haiku 5.5 | CVE-2026-82401 | not recorded | not recorded |

"Agent" is the coding harness that read the case folder and wrote the draft.
"Link" is a public case file or write-up made with that agent and model. Only
the author's account of a lab run counts as verification; provefinch does not
check it.

See also the [LLM handoff workflow](LLM-HANDOFF.md).
