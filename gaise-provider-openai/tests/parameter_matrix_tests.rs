//! Per-family request-shape matrix for Chat Completions.
//!
//! Sources (audited 2026-09-04): the Chat Completions reference, the
//! latest-model guide ("parameter compatibility" for GPT-5.2/5.4), each model
//! page's effort list, and the images guide for `detail: original`. See
//! `wiki/vendor-openai.md#model-family-rules`.

use gaise_core::contracts::{
    GaiseContent, GaiseGenerationConfig, GaiseInstructRequest, GaiseMessage, GaiseTool, OneOrMany,
};
use gaise_provider_openai::contracts::models::OpenAIChatRequest;
use gaise_provider_openai::openai_client::{
    chat_tools_require_responses, gpt6_follows_gpt56_rules, normalize_chat_effort,
    openai_chat_rules,
};

fn approx(value: &serde_json::Value, expected: f64) -> bool {
    value.as_f64().is_some_and(|v| (v - expected).abs() < 1e-5)
}

fn build(model: &str, config: GaiseGenerationConfig, tools: bool) -> serde_json::Value {
    let request = GaiseInstructRequest {
        model: model.to_string(),
        input: OneOrMany::One(GaiseMessage {
            role: "user".into(),
            content: Some(OneOrMany::Many(vec![
                GaiseContent::Text { text: "hi".into() },
                GaiseContent::Image {
                    data: vec![137, 80, 78, 71],
                    format: Some("png".into()),
                },
            ])),
            ..Default::default()
        }),
        generation_config: Some(config),
        tools: tools.then(|| {
            vec![GaiseTool {
                name: "lookup".into(),
                description: None,
                parameters: None,
            }]
        }),
        ..Default::default()
    };
    serde_json::to_value(OpenAIChatRequest::from(&request)).unwrap()
}

fn sink(effort: Option<&str>) -> GaiseGenerationConfig {
    GaiseGenerationConfig {
        temperature: Some(0.3),
        top_p: Some(0.8),
        max_tokens: Some(2048),
        thinking_effort: effort.map(str::to_string),
        input_image_detail: Some("original".into()),
        ..Default::default()
    }
}

fn image_detail(json: &serde_json::Value) -> serde_json::Value {
    json["messages"][0]["content"][1]["image_url"]["detail"].clone()
}

#[test]
fn max_tokens_always_maps_to_max_completion_tokens() {
    for model in [
        "gpt-5.6",
        "gpt-5.4-mini",
        "gpt-4.1",
        "o3",
        "chat-latest",
        "gpt-audio-1.5",
    ] {
        let json = build(model, sink(None), false);
        assert_eq!(json["max_completion_tokens"], 2048, "{model}");
        assert!(
            json.get("max_tokens").is_none(),
            "{model}: legacy max_tokens is never sent"
        );
    }
}

#[test]
fn gpt5_families_drop_sampling_unless_effort_is_none() {
    // Effort explicitly requested: sampling rejected by the API -> omitted.
    for model in [
        "gpt-5.6",
        "gpt-5.6-terra",
        "gpt-5.5",
        "gpt-5.4",
        "gpt-5.4-mini",
        "gpt-5.2",
        "gpt-5.1",
    ] {
        let json = build(model, sink(Some("high")), false);
        assert!(
            json.get("temperature").is_none(),
            "{model}: temperature requires effort none"
        );
        assert!(json.get("top_p").is_none(), "{model}");
        assert_eq!(json["reasoning_effort"], "high", "{model}");

        let json = build(model, sink(Some("none")), false);
        assert!(
            approx(&json["temperature"], 0.3),
            "{model}: sampling is accepted with effort none"
        );
        assert!(approx(&json["top_p"], 0.8), "{model}");
        assert_eq!(json["reasoning_effort"], "none", "{model}");
    }

    // No effort requested: the family default decides.
    for (model, default_is_none) in [
        ("gpt-5.6", false),
        ("gpt-5.5", false),
        ("gpt-5.4", true),
        ("gpt-5.2", true),
        ("gpt-5.1", true),
    ] {
        let json = build(model, sink(None), false);
        assert_eq!(
            json.get("temperature").is_some(),
            default_is_none,
            "{model}: default effort"
        );
        assert!(
            json.get("reasoning_effort").is_none(),
            "{model}: nothing sent when not configured"
        );
    }

    // GPT-5 / mini / nano and the o-series have no `none`: sampling is never accepted.
    for model in [
        "gpt-5",
        "gpt-5-mini",
        "gpt-5-nano-2025-08-07",
        "o3",
        "o4-mini",
        "gpt-5.3-codex",
    ] {
        for effort in [None, Some("none"), Some("high")] {
            let json = build(model, sink(effort), false);
            assert!(json.get("temperature").is_none(), "{model} {effort:?}");
            assert!(json.get("top_p").is_none(), "{model} {effort:?}");
        }
    }
}

#[test]
fn effort_values_are_clamped_per_family() {
    let effort = |model: &str, level: &str| {
        let rules = openai_chat_rules(model);
        normalize_chat_effort(&rules, level)
    };
    assert_eq!(effort("gpt-5.6", "max").as_deref(), Some("max"));
    assert_eq!(
        effort("gpt-5.5", "max").as_deref(),
        Some("xhigh"),
        "5.5 tops out at xhigh"
    );
    assert_eq!(effort("gpt-5.4", "max").as_deref(), Some("xhigh"));
    assert_eq!(
        effort("gpt-5.1", "xhigh").as_deref(),
        Some("high"),
        "5.1 tops out at high"
    );
    assert_eq!(
        effort("gpt-5.1", "minimal").as_deref(),
        Some("low"),
        "5.1 has no minimal: the smallest non-zero level is low"
    );
    assert_eq!(
        effort("gpt-5.1", "ultra").as_deref(),
        Some("high"),
        "ultra = highest the family offers"
    );
    assert_eq!(effort("gpt-5.6", "ultracode").as_deref(), Some("max"));
    assert_eq!(
        effort("gpt-5.5", "extra_high").as_deref(),
        Some("xhigh"),
        "aliases resolve"
    );
    assert_eq!(
        effort("gpt-5.6", "auto"),
        None,
        "auto lets OpenAI apply the default"
    );
    assert_eq!(
        effort("gpt-7-hypothetical", "ultra").as_deref(),
        Some("max"),
        "unknown family: ultra becomes max"
    );
    assert_eq!(
        effort("gpt-5", "none").as_deref(),
        Some("minimal"),
        "GPT-5 has minimal, not none"
    );
    assert_eq!(effort("gpt-5", "max").as_deref(), Some("high"));
    assert_eq!(
        effort("gpt-6-astra", "none").as_deref(),
        Some("low"),
        "GPT-6 Astra rejects none and minimal: the floor is low"
    );
    assert_eq!(effort("gpt-6-astra", "minimal").as_deref(), Some("low"));
    assert_eq!(effort("gpt-6-astra", "ultra").as_deref(), Some("max"));
    assert_eq!(effort("o3", "none").as_deref(), Some("low"));
    assert_eq!(effort("o4-mini", "xhigh").as_deref(), Some("high"));
    assert_eq!(effort("gpt-5.3-codex", "none").as_deref(), Some("low"));
    assert_eq!(effort("gpt-5.6", "disabled").as_deref(), Some("none"));
    assert_eq!(
        effort("gpt-5.6", "deep_think_9000").as_deref(),
        Some("deep_think_9000"),
        "unknown values are forwarded"
    );
    assert_eq!(
        effort("gpt-4.1", "high"),
        None,
        "non-reasoning models never get reasoning_effort"
    );
    assert_eq!(
        effort("gpt-7-hypothetical", "weird").as_deref(),
        Some("weird"),
        "unknown models pass through"
    );

    let json = build("gpt-5.5", sink(Some("max")), false);
    assert_eq!(json["reasoning_effort"], "xhigh");
}

#[test]
fn non_reasoning_families_keep_sampling_and_never_receive_reasoning_effort() {
    for model in [
        "gpt-4.1",
        "gpt-4.1-nano",
        "gpt-4o",
        "chat-latest",
        "gpt-5.3-chat-latest",
        "gpt-audio-1.5",
        "ft:gpt-4.1:acme::abc",
    ] {
        let json = build(model, sink(Some("high")), false);
        assert!(approx(&json["temperature"], 0.3), "{model}");
        assert!(approx(&json["top_p"], 0.8), "{model}");
        assert!(json.get("reasoning_effort").is_none(), "{model}");
        assert_eq!(
            image_detail(&json),
            "high",
            "{model}: original degrades to high"
        );
    }
}

#[test]
fn original_image_detail_only_where_supported() {
    for model in ["gpt-5.6", "gpt-5.5", "gpt-5.4"] {
        assert_eq!(
            image_detail(&build(model, sink(None), false)),
            "original",
            "{model}"
        );
    }
    for model in [
        "gpt-5.4-mini",
        "gpt-5.4-nano",
        "gpt-5.2",
        "gpt-5",
        "o3",
        "gpt-4.1",
    ] {
        assert_eq!(
            image_detail(&build(model, sink(None), false)),
            "high",
            "{model}"
        );
    }
    let json = build(
        "gpt-5.4-mini",
        GaiseGenerationConfig {
            input_image_detail: Some("LOW".into()),
            ..Default::default()
        },
        false,
    );
    assert_eq!(image_detail(&json), "low");
}

#[test]
fn gpt56_function_tools_force_none_and_reopen_sampling() {
    let json = build("gpt-5.6-sol", sink(Some("high")), true);
    assert_eq!(
        json["reasoning_effort"], "none",
        "tools on 5.6 Chat force none"
    );
    assert!(
        approx(&json["temperature"], 0.3),
        "with effort none sampling is valid again"
    );
    let json = build("gpt-5.5", sink(Some("high")), true);
    assert_eq!(json["reasoning_effort"], "high", "rule is specific to 5.6");
    assert!(json.get("temperature").is_none());
}

#[test]
fn responses_only_models_are_identified() {
    for model in [
        "gpt-5.5-pro",
        "gpt-5.2-pro",
        "gpt-5-pro-2025-10-06",
        "o3-pro",
        "gpt-5.6-cyber",
        "gpt-5.5-cyber-preview",
        // GPT-6-Cyber (2026-11-05) lists Chat Completions, but it needs
        // Daybreak Red approval and the `access_programs` field GAISe does
        // not send, so it stays unreachable like the other cyber models.
        "gpt-6-cyber",
        "daybreak-red-latest",
        "gpt-daybreak-red-latest",
        "gpt-daybreak-blue-latest",
        // GPT-Live 1 (2026-09-10) and GPT-Live 1.1 (2026-11-19) are served
        // by the Live API only.
        "gpt-live-1",
        "gpt-live-1.1",
        // GPT-6.2 Astra for Law is `ResponsesOnlyModel` in the Responses
        // reference (2026-11-21).
        "gpt-6.2-astra-law",
        // The Healthcare model configurations (changelog 2026-11-24) are
        // `ResponsesOnlyModel` in the Responses reference.
        "gpt-6.2-astra-healthcare",
        "gpt-6.2-sol-healthcare",
        "gpt-6-astra-healthcare",
        "gpt-6.1-sol-healthcare",
        // Three more Healthcare configurations (changelog 2026-12-11), also
        // `ResponsesOnlyModel`.
        "gpt-6.3-astra-healthcare",
        "gpt-6.1-terra-healthcare",
        "gpt-6-luna-healthcare",
    ] {
        assert!(!openai_chat_rules(model).chat_supported, "{model}");
    }
    for model in [
        "gpt-5.6",
        "gpt-5.4-nano",
        "gpt-4.1",
        "o4-mini",
        "gpt-6-astra",
        "gpt-6.2-astra",
        "gpt-6.2-sol",
        "gpt-7-hypothetical",
    ] {
        assert!(openai_chat_rules(model).chat_supported, "{model}");
    }
}

#[test]
fn gpt6_astra_never_samples_and_needs_responses_for_tools() {
    // Model page + latest-model guide (2026-09-03): Chat Completions is
    // served, but temperature/top_p/logprobs are rejected, `none`/`minimal`
    // effort return 400, and function tools require the Responses API.
    let rules = openai_chat_rules("gpt-6-astra");
    assert!(rules.chat_supported);
    assert!(rules.sampling_never);
    assert_eq!(
        rules.effort_levels,
        ["low", "medium", "high", "xhigh", "max"]
    );
    assert_eq!(rules.default_effort, None, "OpenAI documents no default");

    let json = build("gpt-6-astra", sink(Some("none")), false);
    assert_eq!(json["reasoning_effort"], "low");
    assert!(json.get("temperature").is_none());
    assert!(json.get("top_p").is_none());
    assert_eq!(json["max_completion_tokens"], 2048);
    assert_eq!(image_detail(&json), "original");

    let json = build("gpt-6-astra", sink(None), false);
    assert!(
        json.get("reasoning_effort").is_none(),
        "no effort configured: let OpenAI apply its default"
    );

    assert!(chat_tools_require_responses("gpt-6-astra"));
    assert!(chat_tools_require_responses("ft:gpt-6-astra:acme::abc"));
    for model in ["gpt-5.6", "gpt-5.5", "gpt-4.1", "gpt-7-hypothetical"] {
        assert!(!chat_tools_require_responses(model), "{model}");
    }
}

#[test]
fn gpt6_1_sol_shares_the_astra_profile() {
    // Latest-model guide (2026-09-29): "GPT-6 Astra and GPT-6.1 Sol support
    // Chat Completions, but tool calling requires Responses" and "the `none`
    // and `minimal` reasoning efforts are not supported".
    assert_eq!(
        openai_chat_rules("gpt-6.1-sol"),
        openai_chat_rules("gpt-6-astra")
    );
    let json = build("gpt-6.1-sol", sink(Some("none")), false);
    assert_eq!(json["reasoning_effort"], "low");
    assert!(json.get("temperature").is_none());
    assert!(chat_tools_require_responses("gpt-6.1-sol"));
}

#[test]
fn gpt6_2_astra_and_sol_share_the_astra_profile() {
    // Model pages and reasoning guide (2026-11-17, audited 2026-11-21): both
    // support Chat Completions and Responses, "Tool calling requires the
    // Responses API", `reasoning_effort` `none` is rejected, and
    // `temperature` / `top_p` must be omitted on Chat Completions.
    for model in ["gpt-6.2-astra", "gpt-6.2-sol"] {
        assert_eq!(
            openai_chat_rules(model),
            openai_chat_rules("gpt-6-astra"),
            "{model}"
        );
        assert!(!gpt6_follows_gpt56_rules(model), "{model}");
        assert!(chat_tools_require_responses(model), "{model}");
        let json = build(model, sink(Some("none")), false);
        assert_eq!(json["reasoning_effort"], "low", "{model}");
        assert!(json.get("temperature").is_none(), "{model}");
        assert!(json.get("top_p").is_none(), "{model}");
    }
}

#[test]
fn gpt6_3_astra_shares_the_astra_profile() {
    // Model page and reasoning guide (2026-12-11, audited 2026-12-12): Chat
    // Completions and Responses, "GPT-6.3 Astra supports `low`, `medium`,
    // `high`, `xhigh`, and `max`", no default published. OpenAI states no
    // 6.3-specific sampling or Chat Completions tool rule; the migration
    // guide says to keep most GPT-6.2 Astra settings, so the id keeps that
    // profile: no sampling, tool conversations through Responses.
    let model = "gpt-6.3-astra";
    let rules = openai_chat_rules(model);
    assert_eq!(rules, openai_chat_rules("gpt-6.2-astra"));
    assert!(rules.chat_supported);
    assert!(rules.sampling_never);
    assert_eq!(
        rules.effort_levels,
        ["low", "medium", "high", "xhigh", "max"]
    );
    assert_eq!(rules.default_effort, None);
    assert!(!gpt6_follows_gpt56_rules(model));
    assert!(chat_tools_require_responses(model));
    assert!(chat_tools_require_responses("ft:gpt-6.3-astra:acme::abc"));

    for (given, sent) in [("none", "low"), ("minimal", "low"), ("max", "max")] {
        let json = build(model, sink(Some(given)), false);
        assert_eq!(json["reasoning_effort"], sent, "{given}");
        assert!(json.get("temperature").is_none(), "{given}");
        assert!(json.get("top_p").is_none(), "{given}");
    }
    let json = build(model, sink(None), false);
    assert!(json.get("reasoning_effort").is_none());
}

#[test]
fn gpt6_1_terra_keeps_astra_tool_routing_but_accepts_none() {
    // Model page and changelog (2026-10-26): "`reasoning.effort` supports
    // `none`, `low`, `medium` (default), `high`, `xhigh`, and `max`" and
    // "Tool calling requires the Responses API".
    let rules = openai_chat_rules("gpt-6.1-terra");
    assert_eq!(
        rules.effort_levels,
        &["none", "low", "medium", "high", "xhigh", "max"]
    );
    assert_eq!(rules.default_effort, Some("medium"));
    assert_eq!(openai_chat_rules("gpt-6.1-terra-2026-10-26"), rules);
    assert_eq!(openai_chat_rules("ft:gpt-6.1-terra:acme::abc"), rules);

    let json = build("gpt-6.1-terra", sink(Some("none")), false);
    assert_eq!(json["reasoning_effort"], "none", "none is not clamped");
    assert!(
        json.get("temperature").is_none(),
        "sampling at none is undocumented"
    );
    assert!(json.get("top_p").is_none());
    assert_eq!(image_detail(&json), "original");
    let json = build("gpt-6.1-terra", sink(Some("max")), false);
    assert_eq!(json["reasoning_effort"], "max");

    assert!(chat_tools_require_responses("gpt-6.1-terra"));
    assert!(!gpt6_follows_gpt56_rules("gpt-6.1-terra"));
    // GPT-6.1 Sol and GPT-6 Astra keep their profile.
    assert_eq!(
        openai_chat_rules("gpt-6.1-sol"),
        openai_chat_rules("gpt-6-astra")
    );
}

#[test]
fn gpt6_sol_and_luna_follow_the_gpt_5_6_rules() {
    // Model pages (2026-09-22): effort none..max with medium default, and
    // "Chat Completions supports function calling only with
    // `reasoning_effort` set to `none`".
    for model in ["gpt-6-sol", "gpt-6-luna", "ft:gpt-6-luna:acme::abc"] {
        assert_eq!(
            openai_chat_rules(model),
            openai_chat_rules("gpt-5.6"),
            "{model}"
        );
        assert!(!chat_tools_require_responses(model), "{model}");
    }
    let json = build("gpt-6-sol", sink(Some("none")), false);
    assert_eq!(json["reasoning_effort"], "none");
    let json = build("gpt-6-luna", sink(Some("high")), true);
    assert_eq!(json["reasoning_effort"], "none", "tools force none");
}

#[test]
fn embedding_dimensions_only_for_text_embedding_3() {
    use gaise_core::contracts::{GaiseEmbeddingTask, GaiseEmbeddingsRequest, OneOrMany};
    use gaise_provider_openai::openai_client::openai_embed_request;
    let req = |model: &str, dims: Option<u32>| GaiseEmbeddingsRequest {
        model: model.into(),
        input: OneOrMany::One("hi".into()),
        task: Some(GaiseEmbeddingTask::Query),
        dimensions: dims,
        ..Default::default()
    };
    let dims = |model: &str, d: Option<u32>| {
        let (wire, resolved) = openai_embed_request(&req(model, d));
        let json = serde_json::to_value(&wire).unwrap();
        assert!(json.get("task").is_none() && json.get("input_type").is_none());
        assert!(
            !resolved.normalize_locally,
            "OpenAI vectors are unit length"
        );
        wire.dimensions
    };
    assert_eq!(dims("text-embedding-3-large", Some(5000)), Some(3072));
    assert_eq!(dims("text-embedding-3-small", Some(5000)), Some(1536));
    assert_eq!(dims("text-embedding-3-small", Some(256)), Some(256));
    assert_eq!(
        dims("text-embedding-ada-002", Some(256)),
        None,
        "ada rejects dimensions"
    );
    assert_eq!(dims("text-embedding-3-large", None), None);
    assert_eq!(
        dims("text-embedding-9-future", Some(256)),
        Some(256),
        "unknown models pass through"
    );
    // Task prefixes never touch OpenAI inputs.
    let (wire, _) = openai_embed_request(&req("text-embedding-3-small", None));
    assert_eq!(serde_json::to_value(&wire).unwrap()["input"], "hi");
}
