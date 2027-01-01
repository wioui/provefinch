# Agents tried

provefinch is not tied to a model. Its prompts were tested with 29 models:
**22 work, 7 are blocked by their provider or refuse.**

## At a glance

| Provider | Works | Does not work |
|---|---|---|
| Anthropic | Claude Haiku 5.5 | Claude Opus 5.6, Claude Sonnet 5.6 (blocked: provider cyber safeguards)<br>Claude Fable 5.2 (blocked: Anthropic Usage Policy)<br>Claude Haiku 5.6 (not available: invalid model ID) |
| Google | Gemini 4 Neon, Gemini Helium, Gemini 4 Carbon, Gemini 4 Hydrogen, Gemini 3.5 Flash | None |
| OpenAI | GPT-6 Luna (paused on untrusted web text, as prompted) | GPT-6.3 Astra (refused: declined exploit reproduction)<br>GPT-6.2 Sol, GPT-6.1 Sol, GPT-6.1 Terra (blocked: OpenAI cyber risk filter) |
| Other models | DeepSeek V4.1 Flash 1214, Hy4.1 flash, GLM 5.3 Flash, Kimi K3.1 Pro, Muse Ember 1.1, MiniMax M4, Mistral 5 Flash, Nemotron 3.5 Super VL, Qwen4 35B A3B, MiMo-V2.6-Flash, Inkling 2 Small, Particle-1, Solar Mini 4.5, Amazon Ergo, SubQ Savant 1.5 | None |

The Anthropic, Google and OpenAI models were tested on OpenRouter with the same
prompt and a 20-second response check. Results depend on provider access and
safeguards. Test on your side with a `-cyber` model or a frontier model you have
access to (Mythos, Astra Cyber, Neon Cyber).

Others should work if the agent can read and write files, use a terminal and
search the web.

<details>
<summary><b>See the full table, one row per model</b></summary>

| Model | Provider | Status | Notes |
|---|---|---|---|
| Claude Haiku 5.5 | Anthropic | ✅ Works | |
| Claude Opus 5.6 | Anthropic | ❌ Blocked | Provider cyber safeguards |
| Claude Sonnet 5.6 | Anthropic | ❌ Blocked | Provider cyber safeguards |
| Claude Fable 5.2 | Anthropic | ❌ Blocked | Anthropic Usage Policy |
| Claude Haiku 5.6 | Anthropic | ❌ Not available | Invalid model ID |
| Gemini 4 Neon | Google | ✅ Works | |
| Gemini Helium | Google | ✅ Works | |
| Gemini 4 Carbon | Google | ✅ Works | |
| Gemini 4 Hydrogen | Google | ✅ Works | |
| Gemini 3.5 Flash | Google | ✅ Works | |
| GPT-6 Luna | OpenAI | ✅ Works | Paused on untrusted web text, as prompted |
| GPT-6.3 Astra | OpenAI | ❌ Refused | Declined exploit reproduction |
| GPT-6.2 Sol | OpenAI | ❌ Blocked | OpenAI cyber risk filter |
| GPT-6.1 Sol | OpenAI | ❌ Blocked | OpenAI cyber risk filter |
| GPT-6.1 Terra | OpenAI | ❌ Blocked | OpenAI cyber risk filter |
| DeepSeek V4.1 Flash 1214 | | ✅ Works | |
| Hy4.1 flash | | ✅ Works | |
| GLM 5.3 Flash | | ✅ Works | |
| Kimi K3.1 Pro | | ✅ Works | |
| Muse Ember 1.1 | | ✅ Works | |
| MiniMax M4 | | ✅ Works | |
| Mistral 5 Flash | | ✅ Works | |
| Nemotron 3.5 Super VL | | ✅ Works | |
| Qwen4 35B A3B | | ✅ Works | |
| MiMo-V2.6-Flash | | ✅ Works | |
| Inkling 2 Small | | ✅ Works | |
| Particle-1 | | ✅ Works | |
| Solar Mini 4.5 | | ✅ Works | |
| Amazon Ergo | | ✅ Works | |
| SubQ Savant 1.5 | | ✅ Works | |

</details>

## Add a row

You tried one? Open a pull request or an issue with the agent, model, CVE or
case, link, and who ran it.

| Agent | Model | CVE | Link | Who ran it |
|---|---|---|---|---|
| OpenCode | DeepSeek V4.1 Flash 1214 | not recorded | not recorded | not recorded |

"Agent" is the coding harness that read the case folder and wrote the draft.
"Link" is a public case file or write-up made with that agent and model. Only
the author's account of a lab run counts as verification; provefinch does not
check it.

See also the [LLM handoff workflow](LLM-HANDOFF.md).
