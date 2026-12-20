# GAISe (Generative AI Service)

[![crates.io](https://img.shields.io/crates/v/gaise.svg)](https://crates.io/crates/gaise)
[![docs.rs](https://docs.rs/gaise/badge.svg)](https://docs.rs/gaise)
[![Rust](https://img.shields.io/badge/rust-1.91%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/ikcore/gaise#license)

GAISe is a Rust abstraction over OpenAI, Anthropic, Google Gemini, Vertex AI, Amazon Bedrock, Ollama, ElevenLabs, TypeSafe AI, and xAI. It provides one request/response contract for text, reasoning, tools, images, audio, files, embeddings, and streaming.

Written by Ian Knowles. Project page: [BadAI](https://badai.company/open-source/gaise).

## What's new in 5.5

Three new media operations, with one contract that works across providers:

| Operation | Rust / HTTP | Providers and models |
|---|---|---|
| **Speech-to-text** | `transcribe` · `POST /v1/transcriptions` | OpenAI `gpt-transcribe` (also `whisper-1`, `gpt-4o-transcribe-diarize`), Gemini and Vertex `gemini-transcribe-1` and `gemini-3.5-transcribe`, ElevenLabs `scribe_v3`, `scribe_v2`, and `scribe_v2_medical`, xAI `grok-voice-transcribe-2.0` |
| **Streaming speech-to-text** | `transcribe_connect` · `GET /v1/transcriptions/live` (WebSocket, feature `live`) | ElevenLabs `scribe_v2_realtime` and `scribe_v3_live`, xAI `grok-voice-transcribe-2.0` |
| **Image generation and editing** | `generate_images` · `POST /v1/images` | OpenAI `gpt-image-2`, `gpt-image-2.5-sunburst` and `-flare`; Gemini and Vertex Nano Banana 3, 2.1, Pro, Lite, 3.1 Flash Image and 2.5 Flash Image; Bedrock Stability SD3.5 Large and Stable Image Ultra and Core; xAI Grok Imagine Image 2.0 |
| **Video generation** (async jobs) | `start_video` / `get_video` / `generate_video_and_wait` · `POST /v1/videos`, `GET /v1/videos/{id}` | Vertex `veo-3.1-generate-001`, `-fast-` and `-lite-`; Bedrock Luma Ray 2; xAI Grok Imagine Video 1.5, 1.5 Lite and 1.0 (generate, edit, extend) |

**Transcription returns** words with timings, confidence and speaker labels, as well as segments, per-channel text, detected language, and usage (tokens or audio duration).

**Every media request takes a `provider_options` object** for vendor-only settings. Adapters return an error for any field the provider cannot honour; they never drop it silently.

**Registry:** new capability terms `transcription`, `live_transcription`, `image_generation` and `video_generation`, read with `RegistryModel::media_operations()`. The update also adds these rows:
- Bedrock Stability and Luma;
- Vertex Veo 3.1 and the GA `gemini-3.5-transcribe`;
- ElevenLabs `scribe_v2_realtime`, now its own row;
- retired Imagen and Veo 3.0 rows, and the Gemini API Veo previews, which shut down 2026-10-22.

**Fully additive:** the new methods have defaults, and nothing existing changed shape. The [media guide](wiki/media.md) has the contracts and per-provider rules.

## What's new in 5.0

- **xAI (Grok) provider** in the new [`gaise-provider-xai`](https://crates.io/crates/gaise-provider-xai) crate, on by default in `gaise-client` (feature `xai`):
  - **Chat:** `instruct` and `instruct_stream` for `xai::grok-4.7`, `grok-4.6`, `grok-4.5`, `grok-4.3`, `grok-4.20`, and `grok-build-0.1`. Supports function tools and image input, and returns Grok's reasoning trace as reasoning parts. Usage includes cached, image, and reasoning tokens, plus the request cost in USD ticks.
  - **Reasoning effort** is mapped per model: low to xhigh on grok-4.7 and 4.6, low to high on grok-4.5, and none to xhigh on grok-4.3.
  - **Text-to-speech** as `xai::tts`: mp3, wav, pcm, mulaw, or alaw output at 8–48 kHz, with voice, speed, and per-character timestamps. It is served on the existing `POST /v1/speech*` routes.
  - **Speech-to-speech** with Grok Voice 3.0 (`xai::grok-voice-3.0` or `xai::grok-voice-latest`) over xAI's realtime WebSocket, with the `live` feature. It supports server VAD or manual turns, function tools, and input transcription, and is served on `GET /v1/live`.
  - **Model listing** reports aliases, context length, and the reasoning efforts each model accepts.
- **New registry entries:** 25 xAI models, including:
  - the Grok 4.x text family and Grok Build 0.1;
  - Grok Voice 3.0, and Grok Voice 2.0 (deprecated);
  - the speech-to-text models and the Grok Imagine image and video models, which are listed only, with no GAISe operation yet;
  - the slugs xAI retired on 2026-05-15.

  The new `video_output` capability term describes the video models.
- **Configuration:** `XAI_API_KEY` and `XAI_API_URL` for the HTTP server, and `xai_api_url` / `xai_api_key` on `GaiseClientConfig`.
- **Breaking:** `GaiseClientConfig` has new public fields, so code that builds it as a struct literal needs `..Default::default()`. Nothing changes for existing model ids. See the [changelog](CHANGELOG.md).

## What is included

- A shared `GaiseClient` trait with `instruct`, `instruct_stream`, `embeddings`, `embed_contents` (multimodal embeddings), `decision`, and `decision_with_images`.
- Router-style model names such as `gemini::gemini-3.8-flash`.
- Ordered multimodal content: text, reasoning summaries, images, audio, files, and nested parts.
- Tool calling with nested JSON schemas and provider thought-signature round trips.
- Model-aware reasoning controls, prompt caching, retry handling, modality-aware input/output/total usage reporting, and robust stream framing.
- Generated-image output for Gemini, Vertex AI, and supported Bedrock response shapes.
- Bidirectional OpenAI Realtime, Gemini Live, and xAI speech-to-speech transports, plus ElevenLabs realtime voice.
- Text-to-speech through `GaiseSpeechClient` (ElevenLabs and xAI), as a full clip or streamed.
- Speech-to-text (batch and streaming), image generation and editing, and asynchronous video generation; see [wiki/media.md](wiki/media.md).
- Hermetic mapping and parser tests; live or credentialed checks are opt-in and ignored by default.

## Provider coverage

Model registry audited **2026-12-20**. Newest additions: Gemini Helium (thinking levels `minimal` to `xhigh`) on the Gemini API and Vertex AI, Gemini Live 1 (Live transport), Gemini Decision 2 (Gemini Decisions API; Preview and catalogued on Vertex AI), and Gemini Live Duplex 1 (catalogued); OpenAI GPT-Live 1.2 (catalogued; Live API); TypeSafe Jev 1.16 (`jev-1.16.0`, behind `jev-preview`); ElevenLabs Voice Design v4 (catalogued); Mistral 5 Flash and Nano and Muse Glimmer 1.5 (think levels), the Nemotron 3.5 Decision, Clef 2, and d3.1 Nano decision models, MolmoWeb 2, and EmbeddingGemma Biomed on Ollama. The xAI adapter now honours `retry-after` on ramp-limit 429s. Earlier: OpenAI GPT-6.3 Astra (effort `low` to `max`; tool calls routed to the Responses API; also on Bedrock) and three more Healthcare configurations (catalogued, Responses API only); Gemini Nano Banana 3 on the Gemini API and Vertex AI (`8K` output, and custom `WIDTHxHEIGHT` on Vertex AI) and Gemini Transcribe 1 (custom vocabulary with diarization and word timestamps); Gemini 4 Live Translate and Gemini Robotics ER 2 Streaming on Vertex AI and ElevenLabs Voice Changer v2 (catalogued). OpenAI `gpt-5`, `gpt-5-mini`, `gpt-5-nano`, `gpt-5-pro`, `o3`, and `o3-pro` are shut down (2026-12-11); the Stability AI image models, Kimi K2.5, and GLM 5 are Legacy on Bedrock; the ElevenLabs Voice Changer v1 models are deprecated. Earlier: Z.AI GLM 5.4 on Bedrock (image and video input; effort `low`, `high`, `max`); Qwen 4 (think levels `low`, `high`, `xhigh`), MedGemma 2, Molmo 3, and Ergo (cloud) on Ollama. No other provider changed. Earlier: Gemini 4 Live (thinking levels `minimal` to `high` on the Live transport) and Gemini 4 Live Translate (catalogued) on the Gemini API; Amazon Ergo-1.0 and the OpenAI Daybreak GPT-6 models (GPT-6 Cyber, Daybreak Blue GPT-6 Sol and Luna) on Bedrock; GLM 5.4 and Flint 1.1 on Ollama. Claude Sonnet 4.5 is retired on the Claude API (2026-11-30), OpenAI GPT Image 1.x is shut down (2026-12-01), `gpt-realtime-2` and `gpt-live-1` are deprecated (removal 2027-06-01), and Gemini 4 Argon is deprecated on the Gemini API (routed to Gemini 4 Carbon from 2026-12-15). Earlier: the OpenAI Healthcare model configurations (GPT-6.2 Astra, GPT-6.2 Sol, GPT-6 Astra, and GPT-6.1 Sol Healthcare; catalogued, Responses API only), the 100,000-character limit for ElevenLabs v4 and v4 Turbo, the xAI `grok-4.7-latest` and `grok-4.6-latest` aliases, and GPT-5.6 Cyber on Bedrock in AWS GovCloud. Before that: Gemini 4 Neon for cyber on Vertex AI (Fairwind Program allowlist) and Hy 4 on Ollama. Claude Opus 4.5 is deprecated on the Claude API (retires 2027-01-22) and Legacy on Bedrock (end of life 2027-05-23). Before that: OpenAI GPT-6.2 Astra and GPT-6.2 Sol (also on Bedrock) and GPT-Live 1.1 (catalogued; Live API); Gemini 4 Neon (with the `xhigh` thinking level) on the Gemini API and Vertex AI; Inkling 2 Mini on Ollama. xAI Grok Build 0.1 reached end of life on 2026-11-19, and Vertex AI extended Gemini 3.6 Flash to 2027-01-28. Before that: Claude Fable 5.2 and Mythos 5.2 at Anthropic and on Bedrock; Gemini 4 Carbon and Gemini 4 Hydrogen (with the `xhigh` thinking level) on the Gemini API and Vertex AI; Gemini Decision 1 (catalogued; the Gemini Decisions API is not mapped); ElevenLabs Scribe v3 and Scribe v3 Live; Ripple Preview, Inkling 2 Small, and MiMo V2.6 Pro and Flash on Ollama. OpenAI `gpt-image-2` is deprecated (removal 2027-02-10). Previously: OpenAI GPT Image 2.6 Sunburst and Flare and GPT-6-Cyber (registered, not reachable); Gemini Robotics ER 2 preview with its thinking levels on the Gemini API and Vertex AI, and Gemini Omni 1.2 Flash (Interactions only); Kimi K3.1 on Bedrock and Ollama; MiMo V2.6 and the AutoTrust Jev and pplx-decider-flash decision models on Ollama; ElevenLabs SFX v3. Gemini 2.5 Pro and Flash are deprecated on the Gemini API (routed from 2026-12-01). Earlier still: OpenAI GPT-6.1 Terra (also on Bedrock); TypeSafe Jev 1.14, now behind `jev-latest`; Gemini 3.8 Flash TTS and Flash-Lite TTS on Vertex AI; Amazon Nova 2.5 Sonic on Bedrock; Flint, LFM3, Bonsai 2, and the d3 and d1-omni decision models on Ollama; the xAI Grok 4.7, 4.6, 4.5, 4.3, and 4.20 models, Grok Build 0.1, and Grok Voice 3.0; the OpenAI Decisions API (generally available since 2026-10-22, `gpt-6-luna`); Claude Haiku 5.5 at Anthropic and on Bedrock; Nano Banana 2.1 on the Gemini API and Vertex AI; GLM 5.3 and TwelveLabs Pegasus 1.5 on Bedrock; the Clef, Clef Flash, and Laya decision models, Mistral Large 4, and EmbeddingGemma 2 on Ollama. New model ids work before the registry is updated; the registry only adds limits, lifecycle dates, and per-family parameter rules.

| Provider | crates.io | Main API surface | Current model examples |
|---|---|---|---|
| OpenAI | [`gaise-provider-openai`](https://crates.io/crates/gaise-provider-openai) | Chat Completions, Decisions, Embeddings, Realtime | GPT-6.3 Astra (2026-12-11), GPT-6.2 Astra and Sol, GPT-6 Astra, GPT-6.1 Sol, and GPT-6.1 Terra (text and images; tool calls are routed to the Responses API), GPT-6 Sol/Luna, GPT-5.6 Sol/Terra/Luna, GPT-5.5, GPT-5.4, Realtime 2.1, text-embedding-3; typed decisions on `gpt-6-luna` through the Decisions API (beta); older GPT-5.x and 4.x ids still resolve. GPT-Live 1 and 1.1, GPT Image 2.5, and GPT-Rosalind are catalogued but served by APIs outside the chat client |
| Anthropic | [`gaise-provider-anthropic`](https://crates.io/crates/gaise-provider-anthropic) | Messages | Claude Fable 5.2 and Mythos 5.2 (2026-11-09), Opus 5.5, Sonnet 5.5, Haiku 5.5 (2026-10-07), Mythos 5.1, Opus 5, Sonnet 5; Fable 5.1, Fable 5, Haiku 4.5, and the Opus/Sonnet 4.x line stay available as legacy |
| Gemini | [`gaise-provider-gemini`](https://crates.io/crates/gaise-provider-gemini) | generateContent, Embeddings, Live, Decisions | Gemini Helium (GA 2026-12-18), Gemini 4 Neon (GA 2026-11-18), Gemini 4 Hydrogen (GA 2026-11-12), Gemini 4 Carbon (GA 2026-11-10), Gemini 4 Argon (GA 2026-10-13; deprecated, routed to Carbon from 2026-12-15), Gemini 3.8 Flash (GA 2026-09-02), 3.6 Flash, 3.5 Flash-Lite, 3.1 Pro preview, Nano Banana 3 (2026-12-08) and 2.1, Gemini Transcribe 1 (2026-12-10), Gemini Live 1 (GA 2026-12-16), Gemini 4 Live (GA 2026-12-02), and 3.8 Live, gemini-embedding-2 (text, images, audio, video, and PDF through `embed_contents`); typed decisions on `gemini-decision-2` and `gemini-decision-1` through the Gemini Decisions API |
| Vertex AI | [`gaise-provider-vertexai`](https://crates.io/crates/gaise-provider-vertexai) | generateContent, Embeddings | Gemini Helium, Gemini 4 Neon, Hydrogen, Carbon, and Argon, Gemini 3.8 Flash through 3.1 Flash-Lite, 3.1 Pro preview, image-output models, gemini-embedding-001 and text-embedding-005 |
| Bedrock | [`gaise-provider-bedrock`](https://crates.io/crates/gaise-provider-bedrock) | Converse, ConverseStream, InvokeModel | Claude Fable 5.2 / Fable 5.1 / Opus 5 / Sonnet 5 / Haiku 5.5, Amazon Ergo-1.0, Nova 2 Lite, and Nova Pro/Lite/Micro, OpenAI GPT-6.3 Astra, GPT-6.2 Astra and Sol, GPT-6 Astra, GPT-5.6, and gpt-oss, xAI Grok 4.6, DeepSeek V3.2, Mistral Large 3, Llama 4, Qwen3 Coder; Titan, Cohere, and Nova embeddings |
| ElevenLabs | [`gaise-provider-elevenlabs`](https://crates.io/crates/gaise-provider-elevenlabs) | Text-to-speech and realtime voice | ElevenLabs speech and voice models |
| xAI | [`gaise-provider-xai`](https://crates.io/crates/gaise-provider-xai) | Chat Completions, text-to-speech, speech-to-speech | Grok 4.7, 4.6, 4.5, 4.3, and 4.20 (text and images, tools, reasoning effort; Grok Build 0.1 reached end of life on 2026-11-19); `xai::tts` text-to-speech; Grok Voice 3.0 speech-to-speech over the realtime WebSocket |
| TypeSafe AI | [`gaise-provider-typesafe`](https://crates.io/crates/gaise-provider-typesafe) | Typed decisions (System One) | `typesafe::jev`, `jev-1.14.0`, and `jev-1.16.0` (Jev 1.16, `jev-preview`): Choice, Score, and Noul questions with typed answers and probabilities |
| Ollama | [`gaise-provider-ollama`](https://crates.io/crates/gaise-provider-ollama) | Chat, Embeddings, and typed decisions | Any installed tag (Qwen 3.5–3.8 and Qwen 4, GPT-OSS, Gemma 4, GLM 5.3 and 5.4, Granite 4.2, DeepSeek R1 and V4.1 Flash, Kimi K3, Llama 4, Muse Glimmer, Laguna S/XS 2.1, and the common embedding families); vision, thinking, and tools are model-dependent |

GAISe also wraps ElevenLabs and xAI for text-to-speech and realtime voice (`POST /v1/speech*`, `GET /v1/live`). Model availability changes quickly. [`gaise-core/model-registry.toml`](gaise-core/model-registry.toml) records the 2026-10-09 audit, including provider-specific retirement dates, and is bundled into the `gaise` crate so `list_models` can enrich what each provider's model API leaves out. The [wiki](wiki/README.md) is the complete developer guide: [HTTP API](wiki/api.md), [Rust SDK](wiki/sdk.md), [capabilities](wiki/capabilities.md), the full [model catalog](wiki/models.md), [flow diagrams](wiki/flows.md), [examples](wiki/examples.md), and one page per vendor ([OpenAI](wiki/vendor-openai.md), [Anthropic](wiki/vendor-anthropic.md), [Gemini](wiki/vendor-gemini.md), [Vertex AI](wiki/vendor-vertexai.md), [Bedrock](wiki/vendor-bedrock.md), [Ollama](wiki/vendor-ollama.md), [ElevenLabs](wiki/vendor-elevenlabs.md), [xAI](wiki/vendor-xai.md)).

## Installation

```toml
[dependencies]
gaise = "5"
gaise-client = "5"
tokio = { version = "1", features = ["full"] }

# Or depend on individual adapters:
# gaise-provider-openai = "5"
# gaise-provider-anthropic = "5"
# gaise-provider-gemini = "5"
# gaise-provider-vertexai = "5"
# gaise-provider-bedrock = "5"
# gaise-provider-ollama = "5"
# gaise-provider-elevenlabs = "5"
# gaise-provider-typesafe = "5"
# gaise-provider-xai = "5"
```

## Router quick start

```rust
use gaise_client::{GaiseClientConfig, GaiseClientService};
use gaise_core::contracts::*;
use gaise_core::GaiseClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let service = GaiseClientService::new(GaiseClientConfig {
        gemini_api_key: Some(std::env::var("GEMINI_API_KEY")?),
        ..Default::default()
    });

    let request = GaiseInstructRequest {
        model: "gemini::gemini-3.8-flash".to_string(),
        input: OneOrMany::One(GaiseMessage {
            role: "user".to_string(),
            content: Some(OneOrMany::One(GaiseContent::Text {
                text: "Explain why the sky appears blue.".to_string(),
            })),
            ..Default::default()
        }),
        ..Default::default()
    };

    let response = service.instruct(&request).await?;
    println!("{:?}", response.output);
    Ok(())
}
```

The router strips the provider prefix before calling the adapter. Direct provider clients therefore receive `gemini-3.8-flash`, while `GaiseClientService` receives `gemini::gemini-3.8-flash`.

## Typed decisions (TypeSafe Jev, OpenAI, Gemini, Ollama)

Set `TYPESAFE_API_KEY` for the HTTP server, then send a request to
`POST /v1/decision` (or its alias `POST /v1/systemone`) with model `typesafe::jev`.
Local Ollama decision models use the same request with `ollama::nimble` or
`ollama::tev1` and need Ollama 0.35 or later. OpenAI's Decisions API
uses `openai::gpt-6-luna`, and Google's Gemini Decisions API uses
`gemini::gemini-decision-1`. GAISe maps `jev` to TypeSafe's `jev-latest` and
preserves typed `choice`, `score`, and `noul` answers. Add an `images` array, or
call `GaiseClient::decision_with_images`, to share images with every question on
`typesafe::jev`, `openai::gpt-6-luna`, `gemini::gemini-decision-1` (which also
takes audio, PDF, and video), or an Ollama vision decision model
(`clef`, `clef-flash`, `d1`, `pplx-decider`).

Library callers use `GaiseClient::decision` with `GaiseDecisionRequest` and
`GaiseClientConfig.typesafe_api_key` / `typesafe_api_url`. The `typesafe` feature
is enabled by default. Per-request `connection` overrides follow the same
precedence as other providers. See the [Decision endpoint guide](wiki/decision.md) for full HTTP/Rust
examples, question types, response mapping, configuration, validation, and errors.

## Multimodal input

`GaiseContent::Parts` can be nested; adapters flatten it while preserving order. Image and audio `format` values accept a MIME type or common shorthand such as `png`, `jpeg`, `wav`, or `mp3`.

```rust
let message = GaiseMessage {
    role: "user".to_string(),
    content: Some(OneOrMany::Many(vec![
        GaiseContent::Text {
            text: "Compare this image with the attached report.".to_string(),
        },
        GaiseContent::Image {
            data: std::fs::read("photo.png")?,
            format: Some("image/png".to_string()),
        },
        GaiseContent::File {
            data: std::fs::read("report.pdf")?,
            name: Some("report.pdf".to_string()),
        },
    ])),
    ..Default::default()
};
```

Document support is provider-specific. Anthropic, Gemini, Vertex AI, and Bedrock can receive supported document blocks. Ollama falls back to UTF-8 text. The current OpenAI adapter targets Chat Completions, whose message content does not support Responses-style `input_file`; UTF-8 files are tagged as text and binary files become an explicit unsupported-document marker instead of an invalid wire block.

## Image generation and image editing

Gemini and Vertex image-output models use the common response modality and image controls:

```rust
let request = GaiseInstructRequest {
    model: "gemini::gemini-3.1-flash-image".to_string(),
    generation_config: Some(GaiseGenerationConfig {
        response_modalities: Some(vec!["TEXT".to_string(), "IMAGE".to_string()]),
        image_config: Some(GaiseImageConfig {
            aspect_ratio: Some("16:9".to_string()),
            image_size: Some("2K".to_string()),
        }),
        ..Default::default()
    }),
    input: OneOrMany::One(GaiseMessage {
        role: "user".to_string(),
        content: Some(OneOrMany::One(GaiseContent::Text {
            text: "Create a watercolor landscape.".to_string(),
        })),
        ..Default::default()
    }),
    ..Default::default()
};
```

Returned media appears as `GaiseContent::Image`, `Audio`, or `File` in the normal response. During streaming it arrives as `GaiseStreamChunk::Content`. OpenAI image generation requires its Images API or the Responses image-generation tool and is not represented by the current OpenAI Chat Completions adapter.

For OpenAI image input, set `input_image_detail` to `low`, `high`, `auto`, or (on models that support it) `original`.

## Reasoning and thought summaries

```rust
let config = GaiseGenerationConfig {
    thinking_effort: Some("high".to_string()),
    thinking_tokens: Some(8_192),
    include_thoughts: Some(true),
    max_tokens: Some(32_000),
    ..Default::default()
};
```

| Common field | OpenAI | Anthropic | Gemini / Vertex | Bedrock | Ollama |
|---|---|---|---|---|---|
| `thinking_effort` | `reasoning_effort` | `output_config.effort` plus model-aware thinking | Gemini 3 thinking level | Claude effort or Nova reasoning config | Boolean thinking, or a level string for GPT-OSS, GLM 5.3 and 5.4, Granite 4.2, Inkling 2 Small, and Qwen 4 |
| `thinking_tokens` | Included in completion budget | Manual `budget_tokens` where supported | Gemini 2.5 thinking budget; mapped to a level on 3.x | Provider-specific reasoning budget | Enables thinking where supported |
| `include_thoughts` | Reasoning summary where exposed | `thinking.display` | `includeThoughts` | Returned reasoning content where exposed | Returned `thinking` field |
| `max_tokens` | `max_completion_tokens` | `max_tokens` | `maxOutputTokens` | `maxTokens` | `num_predict` |

Providers may return only a summary or opaque signature, not private chain-of-thought. GAISe represents returned summaries as `GaiseContent::Reasoning { text, signature }`; signatures should be preserved when replaying tool calls. Safety-redacted Anthropic/Bedrock reasoning is represented as `GaiseContent::RedactedReasoning { data }` and must be replayed byte-for-byte rather than displayed.

## Streaming

```rust
use futures_util::StreamExt;

let mut stream = service.instruct_stream(&request).await?;
while let Some(item) = stream.next().await {
    match item?.chunk {
        GaiseStreamChunk::Text(text) => print!("{text}"),
        GaiseStreamChunk::Content(content) => println!("media/reasoning: {content:?}"),
        GaiseStreamChunk::ToolCall { name, arguments, .. } => {
            println!("tool: {name:?} {arguments:?}")
        }
        GaiseStreamChunk::Usage(usage) => println!("usage: {usage:?}"),
    }
}
```

`GaiseStreamAccumulator` converts a stream into one ordered `GaiseMessage`, coalescing adjacent text/reasoning deltas while preserving generated media and tool calls.

## Usage reporting

`GaiseUsage` separates `input`, `output`, and request-wide `total` counters. Where a provider supplies modality details, the corresponding map includes `text_tokens`, `image_tokens`, `audio_tokens`, and `reasoning_tokens`; cache and tool counters are retained as well. OpenAI Chat, Anthropic, Bedrock, and Ollama do not expose every modality split, so GAISe returns their honest aggregate and available details rather than guessing.

Counters in a map can overlap: for example, an aggregate prompt count includes its modality and cache subsets. Do not sum every value. Stream usage events are cumulative snapshots; `GaiseStreamAccumulator` replaces repeated counters so repeated final metadata is not double-counted.

## Embeddings

```rust
let request = GaiseEmbeddingsRequest {
    model: "gemini::gemini-embedding-2".to_string(),
    input: OneOrMany::One("Text to embed".to_string()),
    ..Default::default()
};

let response = service.embeddings(&request).await?;
println!("dimensions: {}", response.output[0].len());
```

OpenAI text-embedding-3, Gemini/Vertex embeddings (gemini-embedding-2), Bedrock Titan/Cohere/Nova, and Ollama embeddings are supported. The common embedding request is currently text-oriented even where a provider offers multimodal embeddings.

## Tool calling

Tool parameters support nested `object` and `array` schemas through recursive `properties` and `items`. A returned tool call contains its provider ID, function name, JSON arguments, and an optional thought signature. When returning a result, set both `tool_call_id` and `tool_name`; the name is optional for providers that only require an ID but is required by current Gemini and Vertex function responses.

```rust
use std::collections::BTreeMap;

let mut properties = BTreeMap::new();
properties.insert(
    "location".to_string(),
    GaiseToolParameter {
        r#type: Some("string".to_string()),
        description: Some("City and country".to_string()),
        ..Default::default()
    },
);

let tool = GaiseTool {
    name: "get_weather".to_string(),
    description: Some("Get current weather".to_string()),
    parameters: Some(GaiseToolParameter {
        r#type: Some("object".to_string()),
        properties: Some(properties),
        required: Some(vec!["location".to_string()]),
        ..Default::default()
    }),
};
```

## HTTP server

```powershell
$env:GEMINI_API_KEY = "..."
cargo run -p gaise-api
```

The Axum service exposes:

- `POST /v1/instruct`
- `POST /v1/instruct/stream` (SSE)
- `POST /v1/embeddings` and `POST /v1/embeddings/contents`
- `POST /v1/decision` (alias `/v1/systemone`)
- `POST /v1/speech`, `POST /v1/speech/stream` (SSE), `POST /v1/speech/audio` (ElevenLabs and xAI)
- `POST /v1/transcriptions`, `GET /v1/transcriptions/live` (WebSocket; `live` feature)
- `POST /v1/images`
- `POST /v1/videos`, `GET /v1/videos/{id}?model=provider::model`
- `GET /v1/live` (WebSocket; `live` feature)
- `GET /v1/models`, `GET /v1/models/limits`, `GET /v1/models/{provider}::{id}`

See [`API_DOCUMENTATION.md`](API_DOCUMENTATION.md) for the wire format.

## xAI: chat, text-to-speech, and speech-to-speech

```rust
use gaise_client::{GaiseClientConfig, GaiseClientService};
use gaise_core::{GaiseClient, GaiseSpeechClient};
use gaise_core::contracts::*;

let service = GaiseClientService::new(GaiseClientConfig {
    xai_api_key: std::env::var("XAI_API_KEY").ok(),
    ..Default::default()
});

// Chat with Grok 4.7 at high reasoning effort.
let reply = service
    .instruct(&GaiseInstructRequest {
        model: "xai::grok-4.7".into(),
        input: OneOrMany::One(GaiseMessage {
            role: "user".into(),
            content: Some(OneOrMany::One(GaiseContent::Text { text: "Hello, Grok".into() })),
            ..Default::default()
        }),
        generation_config: Some(GaiseGenerationConfig {
            thinking_effort: Some("high".into()),
            ..Default::default()
        }),
        ..Default::default()
    })
    .await?;

// Text-to-speech (xAI's TTS endpoint has no model id; `tts` is the routing name).
let clip = service
    .speech(&GaiseSpeechRequest {
        model: "xai::tts".into(),
        input: "Welcome to GAISe.".into(),
        voice: Some("eve".into()),
        format: Some("audio/mpeg".into()),
        ..Default::default()
    })
    .await?;
```

For speech-to-speech, enable the `live` feature and call `live_connect` with `model: "xai::grok-voice-latest"`. See [wiki/vendor-xai.md](wiki/vendor-xai.md) for the full mapping.

## Transcription, images, and video

```rust
use gaise_core::GaiseClient;
use gaise_core::contracts::*;

// Speech-to-text with speakers and word timings.
let transcript = service
    .transcribe(&GaiseTranscriptionRequest {
        model: "elevenlabs::scribe_v2".into(),
        audio: Some(GaiseMediaSource::bytes(std::fs::read("meeting.mp3")?, "audio/mpeg")),
        diarize: true,
        timestamps: Some(GaiseTimestampGranularity::Word),
        ..Default::default()
    })
    .await?;

// Image generation (pass `images` to edit instead).
let picture = service
    .generate_images(&GaiseImageRequest {
        model: "gemini::gemini-nano-banana-2.1".into(),
        prompt: "A lighthouse at dusk, watercolour".into(),
        aspect_ratio: Some("16:9".into()),
        resolution: Some("2K".into()),
        ..Default::default()
    })
    .await?;

// Video: start a job and poll until it finishes.
let video = service
    .generate_video_and_wait(
        &GaiseVideoRequest {
            model: "vertexai::veo-3.1-fast-generate-001".into(),
            prompt: Some("Waves rolling onto a beach at sunrise".into()),
            output_uri: Some("gs://my-bucket/videos/".into()),
            ..Default::default()
        },
        std::time::Duration::from_secs(10),
        std::time::Duration::from_secs(900),
    )
    .await?;
```

## Development and tests

```powershell
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

The default suite does not call provider APIs. Tests requiring credentials, a running Ollama daemon, or external provider initialization are marked `#[ignore]`; do not use `--ignored` unless you intentionally want integration traffic.

## Workspace crates

| Crate | Purpose |
|---|---|
| `gaise` (`gaise-core/`) | Shared trait, contracts, stream accumulator, logging |
| `gaise-client` | Feature-gated provider router |
| `gaise-provider-openai` | OpenAI Chat Completions, Embeddings, Realtime |
| `gaise-provider-anthropic` | Anthropic Messages |
| `gaise-provider-gemini` | Gemini API and Gemini Live |
| `gaise-provider-vertexai` | Vertex AI with service-account authentication |
| `gaise-provider-bedrock` | Bedrock Converse/Invoke and embeddings |
| `gaise-provider-ollama` | Local Ollama chat, embeddings, and typed decisions |
| `gaise-provider-elevenlabs` | ElevenLabs text-to-speech and realtime voice |
| `gaise-provider-typesafe` | TypeSafe typed decisions |
| `gaise-provider-xai` | xAI Grok chat, text-to-speech, and speech-to-speech |
| `gaise-api` | Axum JSON/SSE/WebSocket server |
| `gaise-chatbot` | Example CLI chatbot |

## Environment variables

| Variable | Consumer |
|---|---|
| `OPENAI_API_KEY`, `OPENAI_API_URL` | OpenAI |
| `ANTHROPIC_API_KEY`, `ANTHROPIC_API_URL` | Anthropic |
| `GEMINI_API_KEY`, `GEMINI_API_URL` | Gemini |
| `VERTEXAI_SA_PATH`, `VERTEXAI_API_URL` | Vertex AI |
| `BEDROCK_REGION` and normal AWS credential variables | Bedrock |
| `OLLAMA_URL` | Ollama |
| `ELEVENLABS_API_KEY`, `ELEVENLABS_API_URL` | ElevenLabs |
| `TYPESAFE_API_KEY`, `TYPESAFE_API_URL` | TypeSafe AI |
| `XAI_API_KEY`, `XAI_API_URL` | xAI |
| `GAISE_PORT` | API server; defaults to 3000 |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

Versions 0.2.2 and earlier were published to crates.io under AGPL-3.0-only and remain so; 0.2.3 onward are MIT OR Apache-2.0.
