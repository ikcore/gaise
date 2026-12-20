# Changelog

All notable changes to the GAISe crates are listed here. Every crate in the
workspace shares one version. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): a new or changed model, a lifecycle
change, or an additive adapter feature is a minor release; a change to a public
contract (removed or renamed items, new required fields, changed serialization)
is a major release.

## [5.16.0] - 2026-12-20

Model audit of every provider. All changes are additive. No model id was
removed, and the only alias change follows TypeSafe's own `jev-preview` move.
Request shapes change only for ids that did not exist before (`gemini-helium`,
`gemini-live-1`, `mistral-5-*`, `muse-glimmer-1.5`), plus the xAI retry wait,
which now follows xAI's documented `retry-after` guidance.

### Added
- Gemini API and Vertex AI `gemini-helium` (Gemini Helium, GA 2026-12-18,
  succeeds Gemini 4 Hydrogen): 1,048,576 context, 65,536 output tokens per
  request, thinking levels `minimal`, `low`, `medium`, `high`, `xhigh`. The id
  has no version number, so both adapters now match it by name: they send
  `thinkingLevel` (never `thinkingBudget`, which returns 400 on Vertex AI) and
  omit sampling. Before this, the id fell through to the unknown-family path.
- Gemini API `gemini-live-1` (Gemini Live 1, GA 2026-12-16): the Live
  transport sends it the Gemini 4 Live controls (`MINIMAL` to `HIGH`, no
  `thinking_budget`). It is now the published replacement for
  `gemini-3.8-live`, `gemini-3.8-live-extended-thinking`,
  `gemini-3.1-flash-live-preview`, and
  `gemini-2.5-flash-native-audio-preview-12-2025`.
- Gemini API `gemini-decision-2` (2026-12-15), which works through the
  existing Gemini Decisions mapping, and `gemini-live-duplex-1` (catalogued;
  Live Interactions API only, no GAISe transport).
- Vertex AI `gemini-helium` (short-term availability, global and us endpoints)
  and `gemini-decision-2` (Preview; catalogued, because the Vertex adapter has
  no Decisions route).
- OpenAI `gpt-live-1.2` (GPT-Live 1.2, 2026-12-18; catalogued, Live API only):
  live video input over WebRTC, ten new voices, and `speech_eagerness`.
- TypeSafe `jev-1.16.0` (Jev 1.16, 2026-12-16), TypeSafe's first long-term
  support (LTSafe) model. The TypeSafe README documents the US-only endpoint
  `https://api.us.typesafe.ai`.
- ElevenLabs `eleven_ttv_v4` (Voice Design v4; catalogued).
- Ollama `mistral-5-flash`, `mistral-5-nano` (think levels `low`, `high`,
  `max`), and `muse-glimmer-1.5` (think levels `low`, `medium`, `high`,
  `xhigh`), which now get level strings instead of the boolean toggle; the
  decision models `nemotron-3.5-decision`, `clef-2`, and `d3.1-nano`;
  `molmoweb2`; and `embeddinggemma-biomed`.

### Changed
- xAI: a 429 or 5xx with a `retry-after` header now waits that many seconds
  (capped at 60) before the next attempt, as xAI's new ramp limits
  (429 `slow_down`) ask. Without the header the 400 ms / 800 ms / 1.6 s
  backoff is unchanged.
- TypeSafe: `jev-preview` now resolves to the `jev-1.16.0` row, because
  TypeSafe moved the alias to Jev 1.16 on 2026-12-16. `jev-latest` stays on
  Jev 1.14, and Jev 1.14 and 1.13 are not deprecated.
- Gemini API: `gemini-3.1-flash-tts-preview` now shuts down on 2027-01-30
  (was 2026-12-18).
- Vertex AI: `gemini-live-2.5-flash-native-audio` now retires on 2027-03-31
  (was 2026-12-13).
- Bedrock: Claude Opus 5.5, Sonnet 5.5, and Haiku 5.5 notes record the new
  In-Region (bare id) Regions and the Haiku 5.5 `in.` profile; the Ergo-1.0
  note records that its reasoning effort is fixed.
- Registry notes for every provider record the 2026-12-20 audit, including the
  Claude API's move to P-384 TLS certificates (TLS 1.3 to be required later)
  and xAI audio watermarking. The audit agent's Vertex AI URLs are updated.

## [5.15.0] - 2026-12-12

Model audit of every provider. All changes are additive. No model id or alias
was removed. Request shapes change only for ids that did not exist before:
`gemini-nano-banana-3` and `gemini-transcribe-1`.

### Added
- OpenAI `gpt-6.3-astra` (GPT-6.3 Astra, released 2026-12-11): 1,050,000
  context, 128,000 output, effort `low`, `medium`, `high`, `xhigh`, `max`. It
  takes the existing GPT-6 Astra rules (no sampling, `none` and `minimal`
  clamp to `low`, tool conversations go to the Responses API), so no rule
  table changed.
- OpenAI `gpt-6.3-astra-healthcare`, `gpt-6.1-terra-healthcare`, and
  `gpt-6-luna-healthcare` (2026-12-11): catalogued as Responses-only, so
  `instruct` fails fast for them like the other Healthcare configurations.
- Gemini API and Vertex AI `gemini-nano-banana-3` (GA 2026-12-08): 131,072
  input and 65,536 output tokens, thinking levels `minimal`, `medium`, `high`.
  `generate_images` accepts `resolution` `8K` for it, and on Vertex AI a
  custom `WIDTHxHEIGHT` such as `1536x768`; `512` is rejected for it.
- Gemini API `gemini-transcribe-1` and `gemini-transcribe-live-1`
  (2026-12-10), and Vertex AI `gemini-transcribe-1` (alias
  `gemini-transcribe-live-1`). `transcribe` lets `keyterms` combine with
  diarization and word timestamps on `gemini-transcribe-*` ids.
- `normalize_image_size_for(model, value)` in `gemini_media` and
  `vertexai_media`: the per-model form of `normalize_image_size`, which is
  unchanged.
- Vertex AI `gemini-4-live-translate` (GA, retirement 2027-12-02 or later)
  and `gemini-robotics-er-2-streaming-preview` (Preview 2026-12-08): Live API
  only, catalogued.
- Bedrock `openai.gpt-6.3-astra` (launched 2026-12-11; `us.` and `global.`
  profiles; 1,050,000 context, 130,000 output). It takes the generic Converse
  path.
- ElevenLabs `eleven_voice_changer_v2` (catalogued; speech-to-speech has no
  GAISe surface), and the aliases `eleven_voice_changer_v1_multilingual` and
  `eleven_voice_changer_v1_english` on the Voice Changer v1 row.
- xAI: four more aliases from the model page resolve to
  `grok-4.20-0309-non-reasoning` (`grok-4.20-beta-latest-non-reasoning`,
  `grok-4.20-experimental-beta-0304-non-reasoning`,
  `grok-4.20-experimental-beta-non-reasoning-latest`,
  `grok-4.20-beta-0309-non-reasoning`).

### Changed
- OpenAI `gpt-5`, `gpt-5-mini`, `gpt-5-nano`, `gpt-5-pro`, `o3`, and `o3-pro`
  are `retired`: they shut down on 2026-12-11. The ids still resolve.
- Bedrock `stability.sd3-5-large-v1:0`, `stability.stable-image-ultra-v1:1`,
  and `stability.stable-image-core-v1:1` are `legacy` (end of life
  2027-05-09); `moonshotai.kimi-k2.5` and `zai.glm-5` are `legacy` (end of
  life 2027-04-25, from their model cards).
- Bedrock `zai.glm-5.4` effort values are `low`, `high`, `max` (default
  `max`): AWS corrected the card, which first listed `highest`. Requests are
  unchanged; the adapter sends no effort for GLM.
- Bedrock `openai.gpt-6-cyber`, `openai.gpt-daybreak-blue-6-sol`, and
  `openai.gpt-daybreak-blue-6-luna` record 128,000 max output and effort
  `none` to `max`; the Grok 4.6 and 4.7 notes record reasoning summaries on
  Converse.
- Gemini API: the `gemini-omni-1.1-flash` routing date is 2026-12-10 (was
  2026-12-03); `gemini-3.1-flash-image` and `imagen-*` name
  `gemini-nano-banana-3` as their replacement; `gemini-3.5-transcribe` names
  `gemini-transcribe-1`.
- Vertex AI: retired `imagen-*` names `gemini-2.5-flash-image` and retired
  `gemini-2.0-flash` names `gemini-3.5-flash-lite` as replacements, as the
  model-versions page publishes them.
- Ollama: `deepseek-v4.1-flash:*` is no longer cloud-only (local MLX tag in
  Ollama v0.40.22); `ornith-1.5:*` lists tools and thinking; notes updated for
  `qwen4`, `minimax-m3.1-flash`, and `muse-glimmer`. Requests are unchanged.
- xAI: the `grok-voice-transcribe-2.0` notes record the documented
  `vad_threshold` default of `0`. GAISe sends it only through
  `provider_options`.
- Registry `audited_on` is 2026-12-12. Anthropic, xAI, and TypeSafe were
  re-audited with no model change.

### Deprecated
- ElevenLabs `eleven_multilingual_sts_v2` and `eleven_english_sts_v2` (Voice
  Changer v1) are `deprecated` with no removal date; the replacement is
  `eleven_voice_changer_v2`.

## [5.14.0] - 2026-12-08

Model audit of every provider. All changes are additive. No model id or alias
was removed. Request shapes change only for ids that did not exist before:
`qwen4` tags on Ollama.

### Added
- Bedrock `zai.glm-5.4` (Z.AI GLM 5.4, launched 2026-12-04; `us.` and
  `global.` profiles only, access limited to eligible customers): 1M context,
  128K output, text, image, and video input, effort `low`, `high`, `highest`
  (default `highest`). It takes the generic Converse path, which sends no
  reasoning effort.
- Ollama `qwen4:*` (Ollama v0.40.21, 2026-12-04): 1M context, vision, tools,
  and thinking. `think` is sent as a level string, `low`, `high`, or `xhigh`
  (`medium` clamps to `high`, `max` to `xhigh`, `none` sends `false`).
- Ollama `medgemma2:*` (boolean thinking toggle), `molmo3:*` (no tools or
  thinking), and the cloud-only `ergo:*` (boolean thinking toggle).

### Changed
- Bedrock `zai.glm-5.3` records its documented effort set (`low` … `max`,
  default `max`). Requests are unchanged.
- Bedrock notes: Claude Sonnet 5.5 gains the `jp.` and `ca.` profiles (prefix
  stripping already resolved them), and the Daybreak GPT-5.6 and GPT-6 rows now
  match their models-api-compatibility.html rows.
- Registry `audited_on` is 2026-12-08. OpenAI, Anthropic, Gemini API, Vertex
  AI, ElevenLabs, xAI, and TypeSafe were re-audited with no change.

## [5.13.1] - 2026-12-08

Patch release. No model, contract or request-shape change for valid requests.

### Fixed
- Anthropic: a request never carries an empty text block, which the Messages
  API refuses ("messages: text content blocks must be non-empty"). A history
  can hold one: an assistant turn that was only tool calls, a reply cut off
  before any text, a message with no content, or an empty tool result. Empty
  text blocks are dropped; a message left with nothing is sent as `(empty)`,
  and an empty tool result as `(no output)`.

## [5.13.0] - 2026-12-03

Model audit of every provider. All changes are additive. No model id or alias
was removed. Request shapes change only for ids that did not exist before:
`gemini-4-live` on the Gemini Live transport and `glm-5.4` tags on Ollama.

### Added
- Gemini API `gemini-4-live` (GA 2026-12-02, Live API only), with thinking
  levels `minimal`, `low`, `medium`, and `high`. `gemini-4-live-translate`
  (GA 2026-12-02) is catalogued with no GAISe operation, because the live
  transport does not expose `translationConfig`.
- Bedrock `amazon.ergo-1.0` (launched 2026-12-01; `us.` and `global.`
  inference profiles only) and the OpenAI Daybreak GPT-6 models
  `openai.gpt-6-cyber`, `openai.gpt-daybreak-blue-6-sol`, and
  `openai.gpt-daybreak-blue-6-luna` (launched 2026-12-01; Trusted Access for
  Cyber enrollment required).
- Ollama families `glm-5.4:*` (cloud only, library date 2026-12-01) and
  `flint-1.1:*` (library date 2026-12-02).

### Changed
- The Gemini adapter keeps `MINIMAL` for `gemini-4-live`: `none`, `minimal`,
  and a zero token budget select the fast mode, and `xhigh` / `max` clamp to
  `HIGH`. Without the rule the id fell into the Gemini 4 rule, which clamped
  to `LOW` and so switched the session into background reasoning.
- The Ollama adapter sends `think` as a level string for `glm-5.4` tags
  (`low`, `high`, `max`; `medium` clamps to `high`), as it does for GLM 5.3.
  Without the rule the effort level was lost in a boolean.
- Anthropic `claude-sonnet-4-5-20250929` (alias `claude-sonnet-4-5`) is
  retired: Anthropic retired it on the Claude API on 2026-11-30. The Bedrock
  row is unchanged (AWS lifecycle).
- OpenAI `gpt-image-1.5` (aliases `gpt-image-1-mini`, `chatgpt-image-latest`,
  `gpt-image-1.5-2025-12-16`) is retired: OpenAI shut the GPT Image 1.x
  models down on 2026-12-01.
- Replacements follow the vendors' current pages: `gpt-6.2-sol` for OpenAI
  `gpt-5`, `gpt-5-pro`, `o3`, `o3-pro`, and `gpt-5.1`; `gemini-4-live` (and
  `gemini-4-live-translate`) for the older Gemini API Live models;
  `gemini-3.8-live` for Vertex AI `gemini-live-2.5-flash-native-audio`;
  `claude-sonnet-5-5` for the retired `claude-sonnet-4-20250514`.
- Anthropic `claude-haiku-5-5` gains the `files` capability (the PDF support
  page lists it).
- Vertex AI `gemini-nano-banana-2.1` and `gemini-3.8-flash-cyber` carry the
  thinking levels from the Vertex thinking page as reasoning values.
- The Gemini API `gemini-2.5-pro` and `gemini-2.5-flash` notes record that
  routing to `gemini-3.8-flash` and `gemini-3.5-flash-lite` is in effect
  since 2026-12-01. The adapter still sends `thinkingBudget` and sampling for
  those ids; how the routed endpoints treat them is not documented.
- ElevenLabs `eleven_flash_v2_5` notes give ~100 ms latency (latency page).
- Bedrock notes for the Claude 5 models and GPT-5.6 Sol and Terra now say
  structured outputs are supported, as the model cards do.
- xAI documentation links point to `docs.grok.com`; `docs.x.ai` redirects
  there. The API host is still `api.x.ai`.
- Provider notes now record the 2026-12-03 audit for every provider.

### Deprecated
- OpenAI `gpt-realtime-2` and `gpt-live-1` (deprecated 2026-12-01, shutdown
  2027-06-01; replacements `gpt-realtime-2.1` and `gpt-live-1.1`).
- Gemini API `gemini-4-argon` (deprecated 2026-12-01; requests route to
  `gemini-4-carbon` from 2026-12-15). The Vertex AI row is unchanged.

## [5.12.0] - 2026-11-30

Model audit of every provider. All changes are additive. No model id or alias
was removed. The only request-shape change is for ids that did not exist
before: the OpenAI Healthcare configurations now fail fast instead of being
sent to Chat Completions.

### Added
- OpenAI Healthcare model configurations `gpt-6.2-astra-healthcare`,
  `gpt-6.2-sol-healthcare`, `gpt-6-astra-healthcare`, and
  `gpt-6.1-sol-healthcare` (changelog 2026-11-24). They are served by the
  Responses API only, so they are catalogued with no GAISe operation.
- xAI aliases `grok-4.7-latest` and `grok-4.6-latest`, now listed on the
  model pages.

### Changed
- The OpenAI instruct client fails fast for `gpt-6*-healthcare` ids, which
  the Responses reference lists as Responses-only, instead of sending
  tool-less requests to Chat Completions.
- ElevenLabs `eleven_v4_turbo` now carries `max_input_characters = 100000`,
  and the `eleven_v4` notes cite the 2026-11-23 changelog that raised both
  models from 10,000 to 100,000 characters on every Text to Speech endpoint.
  The `eleven_v3_conversational` notes now give ~165 ms latency.
- Bedrock `openai.gpt-5.6-cyber` notes record the AWS GovCloud (US)
  `us-gov.openai.gpt-5.6-cyber` profile (2026-11-24).
- Ollama `muse-spark-open` notes record the `/api/show` think values seen on
  2026-11-30 (false, low, medium, high, xhigh; default xhigh).
- Provider notes now record the 2026-11-30 audit for every provider,
  including the xAI documentation conflict over the `grok-4.3` effort values
  and the optional Bedrock `projectIdentifier` field (not sent).

## [5.11.0] - 2026-11-25

Gemini Decisions API support. All changes are additive: `decision` on a
`gemini::` model returned "not supported" before, and no other request shape
changes.

### Added
- Gemini `decision` and `decision_with_images` on `gemini::gemini-decision-1`
  through the Gemini Decisions API (`POST /v1beta/decisions`, launched
  2026-11-11, Gemini Developer API only). `noul`, `choice`, and `score`
  questions map onto Gemini's question types of the same names. Media
  passed to `decision_with_images` is sent as inline content blocks: images,
  audio, and PDF or video files.
- New public module `gaise_provider_gemini::gemini_decisions` with
  `decision_request`, `decision_request_with_media`, `map_decision_answers`,
  and `map_decision_usage`.

### Changed
- Registry: `gemini-decision-1` now carries the `decision` operation
  (previously `operations = []`).

## [5.10.0] - 2026-11-24

Model audit of every provider. All changes are additive. No model id or alias
was removed, and no request shape changes: the new ids are covered by the
existing family rules.

### Added
- Vertex AI `gemini-4-neon-cyber-permissive` (GA 2026-11-23, Fairwind Program
  allowlist). It gets `thinkingLevel` LOW to XHIGH and no sampling through the
  existing Gemini 4 Neon prefix rule.
- Ollama family `hy4` (cloud-only `hy4:cloud`, library date 2026-11-19). It
  keeps the boolean `think` toggle, which matches the values `/api/show`
  reports.

### Changed
- OpenAI `gpt-6-rosalind`: the pricing in the notes now follows the pricing
  page ($10 input, $1 cached, $50 output per 1M, short context).
- xAI `grok-build-0.1`: the notes record that the model page, pricing rows,
  and catalog entry are gone. It stays `retired`.
- Provider notes now record the 2026-11-24 audit for every provider,
  including xAI speech-to-text redaction (reachable through
  `provider_options`) and the silent xAI caps on `temperature` and `top_p`.

### Deprecated
- Anthropic `claude-opus-4-5-20251101` (`claude-opus-4-5`) is deprecated
  (2026-11-23). Retirement on the Claude API is scheduled for 2027-01-22;
  replacement `claude-opus-5-5`.
- Bedrock `anthropic.claude-opus-4-5-20251101-v1:0` is Legacy in all
  commercial Regions since 2026-11-23: public extended access from
  2027-02-23, end of life 2027-05-23, and no replacement published.

## [5.9.0] - 2026-11-21

Model audit of every provider. All changes are additive. No model id or alias
was removed. Request shapes change only for ids released since the last
audit.

### Added
- OpenAI `gpt-6.2-astra` and `gpt-6.2-sol` (2026-11-17). Both use the
  existing GPT-6 Astra profile: Chat Completions for text and images, tool
  calls routed to the Responses API, effort `none` clamped to `low`, and no
  sampling. OpenAI lists no full effort set, so the registry leaves
  `reasoning_values` unset.
- OpenAI `gpt-live-1.1` (2026-11-19). It is catalogued only: it runs on the
  Live API, and the instruct and live clients fail fast for it.
- Bedrock `openai.gpt-6.2-astra` and `openai.gpt-6.2-sol` (launched
  2026-11-17; `us.` and `global.` profiles; Converse on bedrock-runtime).
- Gemini API and Vertex AI `gemini-4-neon` (GA 2026-11-18).
- `thinkingLevel` `XHIGH` for `gemini-4-neon` ids in the Gemini and Vertex
  adapters, as for Gemini 4 Hydrogen. Without this rule the generic Gemini 4
  rule would have clamped Neon to `HIGH`.
- Ollama family `inkling-2-mini` (local, 2026-11-20). It keeps the boolean
  `think` toggle, because Ollama publishes no `/api/show` values for it.

### Changed
- The OpenAI instruct client now fails fast for `gpt-6.2-astra-law`, which
  the Responses reference lists as Responses-only. Without this rule it would
  have matched the GPT-6 rule and sent tool-less requests to Chat
  Completions. The id is not registered, because it has no model page.
- Vertex AI `gemini-3.6-flash`: shutdown moved from 2026-11-19 to
  2027-01-28 (new and inactive projects are blocked since 2026-11-19), and the
  replacement is now `gemini-4-hydrogen`. The `gemini-3.7-flash` replacement
  is also now `gemini-4-hydrogen`.
- ElevenLabs `eleven_v4`: `max_input_characters` is now 100,000, following
  the models page.
- Notes for OpenAI `gpt-5.2`, `gpt-5.4`, and `gpt-5.4-mini`: EU data
  residency with the fast or priority tier ends on 2027-01-11. GAISe does not
  send `service_tier`.
- xAI `grok-build-0.1` is retired: it reached end of life on 2026-11-19. Its
  `grok-code-fast-1` aliases still resolve to the row.

## [5.8.0] - 2026-11-14

Model audit of every provider. All changes are additive. No model id or alias
was removed. Request shapes change only for ids released since the last
audit, plus one local check that is now relaxed (ElevenLabs smart mode).

### Added
- Anthropic `claude-fable-5-2` and `claude-mythos-5-2` (2026-11-09; Mythos
  5.2 needs verification). Both get the always-on Fable profile through the
  existing substring rules: adaptive thinking only, effort `low` to `max`,
  no sampling, 128k output.
- Bedrock `anthropic.claude-fable-5-2` and `anthropic.claude-mythos-5-2`
  (launched 2026-11-09; `us.` and `global.` profiles).
- Gemini API and Vertex AI `gemini-4-carbon` (GA 2026-11-10) and
  `gemini-4-hydrogen` (GA 2026-11-12), and Vertex AI
  `gemini-4-carbon-cyber-permissive` (Fairwind Program allowlist).
- `thinkingLevel` `XHIGH` for `gemini-4-hydrogen` ids in the Gemini and
  Vertex adapters. Efforts `xhigh`, `max`, and `ultra` map to `XHIGH`;
  `minimal` and `none` still clamp to `LOW`. Other Gemini 4 ids stop at
  `HIGH`, as before. Without this rule the generic Gemini 4 rule would have
  clamped Hydrogen to `HIGH`.
- Gemini API `gemini-decision-1` (2026-11-11). It is catalogued only: it
  runs on the new Gemini Decisions API (`POST /v1beta/decisions`), which
  GAISe does not map.
- ElevenLabs `scribe_v3` (batch, driven by `transcribe`) and
  `scribe_v3_live` (realtime, driven by `transcribe_connect`), both released
  2026-11-09.
- Ollama families: `ripple-preview`, and the cloud-only `inkling-2-small`,
  `mimo-v2.6-pro`, and `mimo-v2.6-flash`. `inkling-2-small` takes `think`
  as a level string (`low`, `medium`, `high`, `max`); the others take a
  boolean.

### Changed
- ElevenLabs smart mode (`no_verbatim`) is accepted for `scribe_v2_medical`
  and `scribe_v3` as well as `scribe_v2`; the convert reference lists all
  three. It used to be rejected locally for `scribe_v2_medical`.
- Bedrock `openai.gpt-5.6-cyber` and `openai.gpt-daybreak-blue-5.6-sol` are
  now described as reachable through Converse on bedrock-runtime (AWS,
  2026-11-10; `us.` and `global.` profiles; Daybreak access required), with
  the 1,050,000-token context window from their cards. Both were
  `operations = []`.
- Anthropic `claude-fable-5-1` is `legacy` (was `active`); its model page
  carries the label since the Fable 5.2 release.
- OpenAI replacements for `gpt-5`, `gpt-5-mini`, `gpt-5-nano`, `gpt-5-pro`,
  `o3`, and `o3-pro` now name `gpt-6.1-sol`, `gpt-6.1-terra`, and
  `gpt-6-luna` (removal is still 2026-12-11).
- Gemini API shutdown dates: `gemini-3.1-flash-live-preview` has none (the
  2026-11-17 date was withdrawn),
  `gemini-2.5-flash-native-audio-preview-12-2025` moves to 2027-03-31, and
  `gemini-3.1-flash-tts-preview` to 2026-12-18.
- Vertex AI replacements for `gemini-2.5-flash` and `gemini-2.5-flash-lite`
  now name `gemini-3.5-flash-lite` instead of `gemini-3.1-flash-lite`.
- The ElevenLabs realtime `diarize` rejection now says that realtime
  diarization exists on `scribe_v3_live` and is not mapped.
- Notes refreshed:
  - ElevenLabs: `turn_prediction` is documented for `scribe_v3_live` only;
    the adapter still forwards the commit strategy unchanged;
  - Ollama: think levels that ollama.com `/api/show` reports for
    `kimi-k3.1-pro`, `kimi-k3`, `deepseek-v4.1-flash`, `muse-spark-open`, and
    `beam` (the adapter still sends booleans for them), and the new cloud
    model lifecycle page;
  - Bedrock: the Claude Sonnet 4.5 GovCloud lifecycle row, the Mythos 5.1
    retention modes, and Haiku 4.5 compaction;
  - OpenAI: `gpt-6-rosalind` is listed as Responses-only in the API
    reference;
  - every provider's audit notes, including xAI and TypeSafe (no change).

### Deprecated
- OpenAI `gpt-image-2` (deprecated 2026-11-10, removal 2027-02-10;
  replacement `gpt-image-2.6-sunburst` or `gpt-image-2.6-flare`).
- OpenAI `gpt-4o-mini-tts`: the bare id is now in the deprecations table
  (removal 2027-01-06), like its dated snapshots.
- OpenAI `gpt-daybreak-*` aliases are `deprecated` (were
  `limited_availability`); their pages say so and give no shutdown date.

## [5.7.0] - 2026-11-08

Model audit of every provider, xAI included. All changes are additive. No
model id or alias was removed, and requests for registered ids are unchanged.

### Added
- Gemini API and Vertex AI `gemini-robotics-er-2-preview` (and, on the Gemini
  API, `gemini-robotics-er-2-streaming-preview`). Both thinking pages now list
  `thinkingLevel` MINIMAL, LOW, MEDIUM, HIGH (default HIGH). The Gemini and
  Vertex adapters send `thinkingLevel` for any `gemini-robotics-er-2*` id and
  omit sampling, as for the Gemini 3.x family the model is built on. Before
  this release the id carried no version number and fell to the 2.5
  `thinkingBudget` path.
- Gemini API and Vertex AI `gemini-omni-1.2-flash` (GA 2026-11-05). It is
  catalogued only; it is served by the Interactions API.
- OpenAI `gpt-image-2.6-sunburst` and `gpt-image-2.6-flare` (2026-11-04),
  driven by `generate_images`. Their new `complexity`, SVG and GIF output,
  and markup edits are not mapped.
- OpenAI `gpt-6-cyber` (2026-11-05) and `gpt-6-rosalind` (2026-10-30) as
  `limited_availability` rows. `gpt-6-cyber` keeps failing fast in the
  instruct client, like every cyber id: it needs Daybreak Red approval and
  the `access_programs` field, which GAISe does not send.
- OpenAI `gpt-5.5-cyber-preview` (deprecated 2026-11-05, removal 2027-02-01).
- Bedrock `moonshotai.kimi-k3.1` (Kimi K3.1 Pro - Highspeed, launched
  2026-11-04; `us.`, `in.`, and `global.` profiles).
- ElevenLabs `eleven_text_to_sound_v3` (SFX v3), catalogued only.
- Ollama families: chat `mimo-v2.6` and the cloud-only `kimi-k3.1-pro`;
  decision `autotrust-jev` and `pplx-decider-flash`. None of them matches its
  predecessor's glob.
- Aliases: `gpt-image-1.5-2025-12-16` for `gpt-image-1.5`, and three xAI
  `grok-4.20-multi-agent` beta aliases from the models catalog.

### Changed
- Gemini API `gemini-2.5-pro` and `gemini-2.5-flash` are deprecated
  (2026-11-02). From 2026-12-01 requests route to `gemini-3.8-flash` and
  `gemini-3.5-flash-lite`. `gemini-2.5-flash-lite` is not deprecated. The
  adapter still sends `thinkingBudget` and sampling for these ids.
- Gemini API `gemini-omni-1.1-flash` is deprecated and routes to
  `gemini-omni-1.2-flash` from 2026-12-03. Omni 1.2 Flash is now the
  replacement on the Veo rows.
- Vertex AI `veo-3.1-generate-001` and `veo-3.1-fast-generate-001`: retirement
  moved from 2026-11-17 to 2027-05-04 or later (replacement
  `gemini-omni-1.2-flash`). `gemini-omni-flash-preview` and
  `gemini-omni-1.1-flash-preview` are deprecated. The unpublished
  2027-06-30 date on `gemini-omni-flash-preview` was dropped.
- xAI `grok-imagine-image-quality` is retired (2026-11-02). The slug still
  resolves and is served by `grok-imagine-image-2.0` at low quality.
- ElevenLabs `eleven_text_to_sound_v2` is deprecated (removal 2027-03-01),
  and `music_v1` now has a removal date (2027-01-31).
- OpenAI `gpt-image-1.5`: the replacement is now the GPT Image 2.6 models.
- Notes: Claude Opus 4.8 fast mode deprecation, Bedrock Claude 3 Haiku
  regional dates, and a dated 2026-11-08 sentence for every provider.

## [5.6.0] - 2026-10-29

Model audit of every provider, xAI included. All changes are additive. No
model id was removed, and requests for existing ids are unchanged at the
default API versions.

### Added
- OpenAI `gpt-6.1-terra` (released 2026-10-26): its own family rule in
  `openai_chat_rules`. `reasoning_effort` accepts `none` through `max`
  (default `medium`), sampling is never sent, and tool conversations go to
  the Responses API like GPT-6 Astra and GPT-6.1 Sol. Also on Bedrock as
  `openai.gpt-6.1-terra` (`us.` and `global.` profiles).
- `gaise_provider_anthropic::anthropic_client::api_version_rejects_sampling`
  and `strip_for_api_version`. Claude API version `2026-10-21` returns 400
  for `temperature`, `top_p`, or `top_k`, even at their default values. A
  client pinned to that version or a later one with `with_version` now omits
  them. The default `2023-06-01` request is unchanged.
- Vertex AI `gemini-3.8-flash-tts` and `gemini-3.8-flash-lite-tts` (GA
  2026-10-26). Both are catalogued only; text-to-speech is outside the
  adapter.
- Bedrock `amazon.nova-2-5-sonic` (InvokeModelWithBidirectionalStream only).
  It now gets its own limits instead of the `amazon.nova-*` family row.
- Ollama families:
  - chat: `flint`, `lfm3`, `lfm3-vl`, `bonsai-2`, and the cloud-only `beam`
    and `minimax-m3.1-flash`;
  - decision: `d3` and `d1-omni`.
- Alias `gpt-5.4-nano-2026-03-17` for `gpt-5.4-nano`.

### Changed
- TypeSafe `jev-latest` now points to Jev 1.14, so `typesafe::jev` is served
  by Jev 1.14. `jev-1.14.0` is `active` (was `preview`). `jev-1.13.0` still
  resolves and still selects Jev 1.13 upstream.
- Bedrock `xai.grok-4.7`: 524,288-token context shared by input and output,
  and client-side tools, per the current card.
- OpenAI Decisions API notes and docs: generally available since 2026-10-22.
- Notes refreshed:
  - Bedrock: Claude 3 Haiku regional Legacy rows now end 2026-11-13;
    TwelveLabs Marengo 3.0 is Legacy in ap-northeast-2.
  - Ollama: `d1:2b` and the Nemotron 3.5 Bolt e4b size.
  - Every re-audited provider has a dated audit note.

### Deprecated
- Retired after their vendor shutdown dates:
  - OpenAI, shut down 2026-10-23: `o1` (with `o1-pro`), `o3-mini`, `o4-mini`,
    `gpt-4o-2024-05-13`, `gpt-4-turbo`, `gpt-4` (with `gpt-4-0613` and
    `gpt-4-1106-preview`), `gpt-3.5-turbo`, `gpt-4.1-nano`, and `gpt-image-1`.
  - Gemini API, shut down 2026-10-22: `veo-3.1-generate-preview` (with its
    fast and lite aliases) and `gemini-omni-flash-preview`.
  - Bedrock, AWS EOL 2026-10-14: `anthropic.claude-sonnet-4-20250514-v1:0`.

## [5.5.1] - 2026-10-17

### Fixed
- Parallel function calls in speech-to-speech sessions (xAI `grok-voice-*`
  and OpenAI Realtime). Before, each `ToolResponse` was followed by its own
  `response.create`, so with two parallel calls the model could resume
  speaking after the first result and before the second arrived. Now
  `response.create` is sent once, after the response that issued the calls
  has finished and every call has an output. That is what xAI requires
  ("Do not send `response.create` until all function call outputs have been
  submitted"). A single call behaves as before.

### Added
- `gaise_core::contracts::LiveToolCallGate`, the state machine both live
  clients use for this. It also has `observe_tool_calls` helpers in the xAI
  and OpenAI live modules.

## [5.5.0] - 2026-10-17

Media operations: speech-to-text (batch and streaming), image generation and
editing, and asynchronous video generation. The contracts were designed by
comparing OpenAI, Google, Bedrock, ElevenLabs, and xAI. Every change is
additive: new trait methods have defaults, and existing types, enums, and
model ids are unchanged.

### Added
- `gaise-core` media contracts:
  - Shared: `GaiseMediaSource` and `GaiseGeneratedMedia`.
  - Transcription: `GaiseTranscriptionRequest` / `Response` with words,
    segments, channels, and speakers.
  - Images: `GaiseImageRequest` / `Response`.
  - Video: `GaiseVideoRequest`, `GaiseVideoJob`, `GaiseVideoJobRequest`, and
    `GaiseJobStatus`.
  - Streaming transcription: `GaiseTranscriptionSessionConfig` /
    `Input` / `Event` / `Session`, with partial and final transcripts and
    end-of-utterance marks.
  - `GaiseAudioFormat`, plus the non-exhaustive `GaiseMediaOperation` enum.
- Default methods `GaiseClient::transcribe`, `generate_images`,
  `start_video`, and `get_video`, plus `GaiseLiveClient::transcribe_connect`.
- Router: routes all five methods by `provider::model` and logs size
  summaries, never media bytes. New helper
  `GaiseClientService::generate_video_and_wait`.
- HTTP:
  - `POST /v1/transcriptions` and `POST /v1/images`.
  - `POST /v1/videos` (answers `202` with the job) and
    `GET /v1/videos/{id}?model=`.
  - `GET /v1/transcriptions/live` (WebSocket, `live` feature).
- Providers:
  - OpenAI: transcription (`gpt-transcribe`, `whisper-1`,
    `gpt-4o-transcribe-diarize`) and images (gpt-image-2 and 2.5;
    generations and JSON edits).
  - Gemini API: transcription (`gemini-3.5-transcribe`) and Nano Banana
    images.
  - Vertex AI: transcription, Nano Banana images, and Veo 3.1 video
    (`predictLongRunning` / `fetchPredictOperation`).
  - Bedrock: Stability AI images (SD3.5 Large, Stable Image Ultra and
    Core) and Luma Ray 2 video (`StartAsyncInvoke`; needs an `s3://`
    `output_uri`).
  - ElevenLabs: Scribe v2 transcription and streaming transcription
    (`scribe_v2_realtime`).
  - xAI: transcription and streaming transcription (`/v1/stt`), Grok
    Imagine images, and Grok Imagine video (generate, edit, extend).
- Registry:
  - Capability terms `transcription`, `live_transcription`,
    `image_generation`, and `video_generation`, with
    `RegistryModel::media_operations`.
  - New rows:
    - Bedrock: `stability.sd3-5-large-v1:0`,
      `stability.stable-image-ultra-v1:1`,
      `stability.stable-image-core-v1:1`, and `luma.ray-v2:0`.
    - Vertex: `veo-3.1-generate-001`, `-fast-`, and `-lite-`, and
      `gemini-3.5-transcribe`.
    - ElevenLabs: `scribe_v2_realtime`.
    - Retired: Imagen (Gemini API and Vertex) and Veo 3.0.
    - Gemini API Veo 3.1 previews, deprecated with shutdown on
      2026-10-22.
  - The generated tables show media operations as `T`, `W`, `P`, and `M`.
- `wiki/media.md`, and media sections on every affected vendor page.

### Changed
- `elevenlabs::scribe_v2_realtime` now resolves to its own registry row,
  which carries `live_transcription`. Before, it was an alias of
  `scribe_v2`.

## [5.0.0] - 2026-10-17

xAI (Grok) is a new provider covering chat, text-to-speech, and
speech-to-speech. This is a major release because `GaiseClientConfig` gains
public fields. Nothing changes for existing model ids.

### Added
- New crate `gaise-provider-xai`:
  - `GaiseClientXai` implements `GaiseClient` (`instruct`, `instruct_stream`,
    `list_models`) on xAI Chat Completions, with function tools, image input,
    `reasoning_content` mapped to reasoning parts, and usage including
    `cost_in_usd_ticks`.
  - `GaiseClientXai` also implements `GaiseSpeechClient` on `POST /v1/tts`,
    routed as `xai::tts` because the endpoint has no model id. It supports
    mp3, wav, pcm, mulaw, and alaw output, and character timestamps.
  - `GaiseClientXaiLive` (feature `live`) runs speech-to-speech over
    `wss://api.x.ai/v1/realtime` (`grok-voice-3.0`, `grok-voice-latest`):
    24 kHz PCM16, server VAD or manual turns, function tools, and input
    transcription.
  - `xai_chat_rules` sets the `reasoning_effort` values each family accepts:
    - grok-4.7 and 4.6: low to xhigh; reasoning cannot be disabled.
    - grok-4.5: low to high.
    - grok-4.3: none to xhigh.
    - Never sent for grok-4.20, grok-build-0.1, or the retired slugs.
    - The multi-agent, Imagine, and voice models fail fast before any HTTP
      call.
- `gaise-client` feature `xai` (on by default). The router resolves `xai::`
  for instruct, speech, and live. `configured_providers` lists `xai` when a
  key is set.
- `gaise-api` reads `XAI_API_KEY` and `XAI_API_URL` and has a new `xai`
  feature (on by default). The speech routes are served when either
  `elevenlabs` or `xai` is enabled.
- Registry: an `xai` provider entry and 25 models.
  - Current text models: grok-4.7, grok-4.6, grok-4.5, grok-4.3, grok-4.20
    (reasoning and non-reasoning), and grok-build-0.1.
  - The grok-4.20 multi-agent model is registered as Responses-only.
  - Slugs retired on 2026-05-15 are marked retired; they redirect upstream
    to grok-4.3.
  - Grok Voice 3.0, and Grok Voice 2.0 (deprecated).
  - `tts`, the speech-to-text models, and the Grok Imagine image and video
    models.
- Registry capability term `video_output`.
- `wiki/vendor-xai.md`.

### Changed
- **Breaking:** `GaiseClientConfig` has new `xai_api_url` and `xai_api_key`
  fields (behind the `xai` feature). Code that builds the struct with a
  literal and no `..Default::default()` must add them.
- `GaiseClientService`'s speech methods and its `GaiseSpeechClient` impl are
  compiled when either the `elevenlabs` or the `xai` feature is enabled.

## [4.5.0] - 2026-10-16

Model audit of every provider. TypeSafe now takes images (Jev 1.13 and 1.14);
Vertex AI 12-month dates for Gemini 4 Argon and 3.8 Flash/Live; new Ollama
decision and Nemotron families. Plain `decision` requests are unchanged for
every existing model id.

### Added
- TypeSafe image input: `GaiseClientTypeSafe` implements
  `GaiseClient::decision_with_images` (so `POST /v1/decision` with `images` now
  works for `typesafe::*`). Images go in TypeSafe's top-level `assets` map as
  base64 PNG/JPEG under fresh references, with the
  `TypeSafe-Danger-Zone-Images: true` header; the references are listed under
  `images` in the state (an object or `null` state gains the field; any other
  state is wrapped as `{"state": ..., "images": [...]}`). TypeSafe labels images
  Dreamer-ready.
- `GaiseClientTypeSafe::decision_with_assets` for caller-placed image
  references, `GaiseClientTypeSafe::with_long_context` (sends
  `TypeSafe-Danger-Zone-Long-Context: true`, 262k tokens), the `IMAGES_HEADER`
  and `LONG_CONTEXT_HEADER` constants, and `contracts::ImageAsset`.
- Registry rows: `typesafe::jev-1.14.0` (preview, released 2026-10-14), Ollama
  decision families `d1:*` and `pplx-decider:*` (both take images), and Ollama
  chat families `nemotron-3.5-super:*`, `nemotron-3.5-bolt:*`, and
  `muse-spark-open:*` (cloud tag only).
- Hermetic TypeSafe image tests and lookup pins for every new or changed row.

### Changed
- `typesafe::jev` gains the `image_input` capability. The `jev-preview` alias
  now resolves to the `jev-1.14.0` row, following TypeSafe, which moved it to
  Jev 1.14 on 2026-10-14; `jev`, `jev-latest`, and `jev-1.13.0` are unchanged.
- Vertex AI: `gemini-4-argon` (not before 2027-10-13), `gemini-3.8-live`
  (2027-09-25), and `gemini-3.8-flash` (2027-09-02) now carry the published
  12-month retirement floors; `gemini-3.8-flash` moves from `short_term_active`
  to `active`.
- Ollama: Clef runs in Ollama's cloud since v0.40.5 (`clef:cloud` through a
  signed-in local server); the local 64 KiB limit now excludes images.
- Anthropic: fast mode for Opus 5.5 left research preview (GAISe never sends
  `speed`). OpenAI: GPT-Live's native Decisions delegation noted. Bedrock:
  Claude Sonnet 4 is past its EOL date but still labelled Legacy; Claude 3 Haiku
  regional EOL on 2026-10-17. Gemini API and ElevenLabs: audit notes only.

## [4.4.0] - 2026-10-14

Model audit of every provider: Gemini 4 Argon on both Google surfaces, three
new Ollama decision families, and the GPT-4o / GPT-4.1 deprecations. Registry
and documentation only; no request shape changes.

### Added
- Registry rows: `gemini::gemini-4-argon` (GA 2026-10-13), `vertexai::gemini-4-argon`
  and `vertexai::gemini-4-argon-cyber-permissive` (allowlisted), and the Ollama
  decision families `nimble-v3:*`, `kev:*`, and `strands-decider:*`.
- Hermetic tests pinning Gemini 4 Argon's token-budget-to-`thinkingLevel`
  mapping in the Gemini and Vertex AI crates, and lookup pins for every new row.

### Changed
- Gemini 4 Argon is now documented rather than a forward guard: it already
  received `thinkingLevel` (LOW/MEDIUM/HIGH, MINIMAL clamped to LOW) and no
  sampling. Non-streaming requests above 32,768 output tokens return 400
  upstream; GAISe does not implement long decode.
- Bedrock: Claude Sonnet 4.5 and Llama 4 Maverick Legacy dates, Pegasus 1.5
  launch date, GPT-5.6 limits (1,050,000 / 128,000), GPT-6 Sol/Luna InvokeModel
  support, and the removed Opus 5 access gate.
- Ollama decision limits updated for v0.40.4 (2-10 score levels, empty state
  rejected server-side) and the `think` string rules.
- Anthropic Haiku 5.5 and Mythos 5 / 5.1 notes; ElevenLabs and TypeSafe audit notes.

### Deprecated
- OpenAI `gpt-4o`, `gpt-4o-mini`, `gpt-4.1`, and `gpt-4.1-mini` (removal
  2027-01-14, replacement `gpt-6-luna`).
- Gemini API `gemini-3.7-flash` and `gemini-3.5-flash` (no shutdown date;
  requests are routed to `gemini-3.8-flash` and `gemini-3.6-flash`). Vertex AI
  lifecycles are unchanged.

## [4.3.0] - 2026-10-09

Model audit of every provider, plus OpenAI's Decisions API (public beta since
2026-10-06), image input for decisions, and multimodal embeddings for
`gemini-embedding-2`. Every change is additive.

### Added
- OpenAI Decisions API: `GaiseClient::decision` on `openai::gpt-6-luna` sends
  `POST /v1/decisions`. Questions map to named `predicate` / `choice` / `score`
  questions, answers are matched back by name, and a refused question fails the
  call. New `gaise_provider_openai::decisions` module (`decision_request`,
  `decision_request_with_images`, `map_decision_answers`, `map_decision_usage`).
- `GaiseClient::decision_with_images` (default: unsupported unless the image list
  is empty), implemented for OpenAI (base64 data URLs, up to 128 images) and
  Ollama (`images` on `/v1/systemone` for Clef and Clef Flash), and forwarded by
  the router. `POST /v1/decision` accepts an optional `images` array.
- `GaiseContentEmbeddingsRequest` and `GaiseClient::embed_contents`: one embedding
  per `GaiseContent` item (a `parts` item is one aggregated embedding). Gemini
  sends images, audio, video (`File` named `*.mp4` / `*.mov`), and PDFs to
  `gemini-embedding-2`; text-only requests fall back to `embeddings` on every
  client. New route `POST /v1/embeddings/contents`.
- Anthropic: `claude-haiku-5-5`. Bedrock: `anthropic.claude-haiku-5-5`,
  `zai.glm-5.3`, and `twelvelabs.pegasus-1-5-v1:0` (listed only).
- Gemini API and Vertex AI: `gemini-nano-banana-2.1`.
- Ollama: `clef`, `clef-flash`, and `laya` decision models, `mistral-large-4`
  (cloud), and `embeddinggemma-2`. ElevenLabs: `scribe_v2_medical` (listed only).

### Changed
- `claude-haiku-5*` ids (Anthropic and Bedrock) use the Opus 5 / Sonnet 5 rules:
  adaptive thinking only, five effort levels, thinking can be turned off, and no
  sampling parameters. Before this release they fell through to manual budgets.
- `gemini-nano-banana-*` ids (Gemini and Vertex) use `thinkingLevel` with MINIMAL,
  MEDIUM, and HIGH and never receive sampling parameters, instead of the
  Gemini 2.5 `thinkingBudget` path.
- `gpt-6-luna` gains the `decision` capability and operation.
- Lifecycle: `gpt-5.1` and `gpt-5.4-nano` deprecated (shutdown 2027-04-01);
  `gpt-image-1` and `gpt-image-1.5` now point to GPT Image 2.5; `claude-haiku-4-5`
  is Legacy; Gemini API `gemini-3.1-flash-image` deprecated, and new shutdown
  dates for the 3.1 Flash Live, 2.5 native audio, 3.1 Flash TTS, Omni Flash
  previews, and 2.5 Flash Image; Vertex `gemini-3.6-flash` (2026-11-19) and
  `gemini-3.7-flash` (2027-01-28) retirement dates; Bedrock Claude Sonnet 4.5
  and Llama 4 Maverick are Legacy, and the Haiku 4.5, Opus 4.5, and Sonnet 5.5
  notes are corrected.

## [4.2.0] - 2026-10-01

Model audit of every provider. Gemini 4 Argon was announced on 2026-09-30 but
has no API model id yet, so it has no registry row; Gemini 4 ids get the Gemini 3
request rules in advance.

### Added
- Gemini API: `gemini-3.8-live`, `gemini-3.8-live-extended-thinking`,
  `gemini-3.8-flash-tts`, and `gemini-3.8-flash-lite-tts`.
- Vertex AI: `gemini-3.8-flash-cyber` (allowlist) and `gemini-3.8-live` (listed
  only; the Vertex crate has no Live transport).
- Bedrock: `openai.gpt-6.1-sol`, `openai.gpt-6-sol`, `openai.gpt-6-luna`,
  `moonshotai.kimi-k3`, and `xai.grok-4.7`.
- ElevenLabs: `eleven_v4` and `eleven_v4_turbo`, served through the
  text-to-dialogue WebSocket.
- `gemini_major_version` (Gemini and Vertex crates) and
  `live_model_rejects_thinking_config` (Gemini crate).
- Ollama listings map the `/api/show` `decision` capability (Ollama 0.35.1) to the
  `decision` operation.

### Changed
- Gemini 4 and later ids (`gemini-<major>` with major 4 or more) use
  `thinkingLevel` without MINIMAL and never receive sampling parameters, instead of
  the Gemini 2.5 `thinkingBudget` path. This is a forward guard until Google
  publishes a Gemini 4 contract.
- The Gemini Live transport no longer sends `thinkingConfig` to `gemini-3.8-live`,
  and clamps MINIMAL to LOW on `gemini-3.8-live-extended-thinking`.
- Replacement models and dates updated for Gemini 3.1 Flash Live, the 2.5 native
  audio and TTS previews, Vertex Gemini 3.6/3.7 Flash and 2.5, and the Vertex
  2.5 Flash Image retirement (now 2027-03-15).
- The Bedrock gpt-oss note reflects AWS's correction: Responses is served on
  bedrock-mantle only.

### Deprecated
- `claude-sonnet-4-5-20250929`: retires on the Claude API on 2026-11-30;
  replacement `claude-sonnet-5-5`.

### Removed
- Marked retired (ids still resolve): Gemini API `gemini-omni-flash-preview`, and
  Bedrock Nova Premier, Nova Sonic v1, Nova Reel v1, and Nova Canvas.

## [4.1.0] - 2026-09-30

### Added
- Ollama decision models: `ollama::nimble` and `ollama::tev1` work through
  `GaiseClient::decision`, using Ollama's `POST /v1/systemone` (Ollama 0.35+).
- Registry rows `nimble:*` and `tev1:*`; Ollama model listings mark them with the
  `decision` operation.
- Shared System One wire helpers in `gaise`: `DecisionWireRequest`,
  `DecisionWireResponse`, `DecisionWireUsage`, `GaiseDecisionRequest::wire`, and
  `GaiseDecisionRequest::check_answers`.

### Changed
- `POST /v1/systemone` is documented as a supported alias of `POST /v1/decision`
  instead of a deprecated one.

## [4.0.1] - 2026-09-30

### Added
- GPT-6 Astra and GPT-6.1 Sol tool calling: tool conversations for these models
  are sent to the OpenAI Responses API (stateless, with reasoning replayed through
  `GaiseContent::Reasoning`). Tool-free requests stay on Chat Completions.

### Changed
- `gpt-6-astra` and `gpt-6.1-sol` are marked tool-capable in the registry.

## [4.0.0] - 2026-09-30

### Changed
- **Breaking:** the typed-decision operation is renamed from `system_one` to
  `decision`: `GaiseClient::decision`, `GaiseDecisionRequest` /
  `GaiseDecisionResponse`, `GaiseOperation::Decision` (serialized `decision`),
  `POST /v1/decision`, and the `decision` registry capability. The old Rust names
  remain as deprecated aliases.
- Opus 5.5 and Sonnet 5.5 use the always-on thinking profile on the Anthropic and
  Bedrock adapters; GPT-6 Sol and Luna follow the GPT-5.6 Chat Completions rules.

### Added
- Models `gpt-6.1-sol`, `gpt-6-sol`, `gpt-6-luna`, `claude-opus-5-5`,
  `claude-sonnet-5-5`, `anthropic.claude-opus-5-5`, and
  `anthropic.claude-sonnet-5-5`.

### Deprecated
- `claude-opus-5` and `claude-sonnet-5` moved to `legacy` (still served).

## [3.0.1]

### Changed
- Documentation for System One and the provider packages.

## [3.0.0]

### Added
- TypeSafe AI provider (`gaise-provider-typesafe`) with Jev typed decisions
  (System One).

## [0.2.3]

### Changed
- Relicensed to MIT OR Apache-2.0. Releases 0.2.2 and earlier remain AGPL.

## [0.2.2] - 2026-09-12

### Added
- Model audit 2026-09-12: GPT-Live 1, GPT-6 Astra general availability, Ollama
  GLM 5.3 and Granite 4.2. Fixed Gemini Live VAD sensitivity values.

## [0.2.1] - 2026-09-04

### Added
- Model audit 2026-09-04: GPT-6 Astra, Claude 5.1, Gemini 3.8, and the Bedrock
  catalog.

## [0.2.0]

### Added
- Model discovery, per-family parameter rules, a shared reasoning vocabulary,
  ElevenLabs speech, standardized embeddings, the model limits matrix
  (`/v1/models/limits`), and the wiki.

[5.16.0]: https://github.com/ikcore/gaise/pull/38
[5.15.0]: https://github.com/ikcore/gaise/pull/37
[5.14.0]: https://github.com/ikcore/gaise/pull/36
[5.13.1]: https://github.com/ikcore/gaise/pull/35
[5.13.0]: https://github.com/ikcore/gaise/pull/34
[5.12.0]: https://github.com/ikcore/gaise/pull/32
[5.11.0]: https://github.com/ikcore/gaise/pull/31
[5.10.0]: https://github.com/ikcore/gaise/pull/29
[5.9.0]: https://github.com/ikcore/gaise/pull/27
[5.8.0]: https://github.com/ikcore/gaise/pull/26
[5.7.0]: https://github.com/ikcore/gaise/pull/25
[5.6.0]: https://github.com/ikcore/gaise/pull/24
[5.5.1]: https://github.com/ikcore/gaise/pull/23
[5.5.0]: https://github.com/ikcore/gaise/pull/22
[5.0.0]: https://github.com/ikcore/gaise/pull/21
[4.5.0]: https://github.com/ikcore/gaise/pull/20
[4.4.0]: https://github.com/ikcore/gaise/pull/19
[4.3.0]: https://github.com/ikcore/gaise/pull/18
[4.2.0]: https://github.com/ikcore/gaise/pull/17
[4.1.0]: https://github.com/ikcore/gaise/commit/81116ed
[4.0.1]: https://github.com/ikcore/gaise/pull/15
[4.0.0]: https://github.com/ikcore/gaise/pull/14
[3.0.1]: https://github.com/ikcore/gaise/pull/13
[3.0.0]: https://github.com/ikcore/gaise/pull/12
