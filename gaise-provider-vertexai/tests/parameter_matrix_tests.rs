//! Per-family `generationConfig` matrix for Vertex AI.
//!
//! Sources (audited 2026-09-04): Gemini API / Vertex AI thinking guides,
//! the generateContent reference, model pages, and the 2026-07-21 changelog
//! deprecating sampling parameters (see `wiki/vendor-vertexai.md#model-family-rules`).

use gaise_core::contracts::{
    GaiseContent, GaiseGenerationConfig, GaiseInstructRequest, GaiseMessage, OneOrMany,
};
use gaise_provider_vertexai::contracts::models::{
    GoogleInstructRequest, GoogleParameters, gemini_major_version,
};

fn build(model: &str, config: GaiseGenerationConfig) -> GoogleParameters {
    let request = GaiseInstructRequest {
        model: model.to_string(),
        input: OneOrMany::One(GaiseMessage {
            role: "user".into(),
            content: Some(OneOrMany::One(GaiseContent::Text { text: "hi".into() })),
            ..Default::default()
        }),
        generation_config: Some(config),
        ..Default::default()
    };
    GoogleInstructRequest::from(&request)
        .generation_config
        .expect("generation config")
}

fn sink(effort: Option<&str>, tokens: Option<usize>) -> GaiseGenerationConfig {
    GaiseGenerationConfig {
        temperature: Some(0.3),
        top_p: Some(0.8),
        top_k: Some(20),
        max_tokens: Some(2048),
        thinking_effort: effort.map(str::to_string),
        thinking_tokens: tokens,
        ..Default::default()
    }
}

const GEMINI_3_TEXT: &[&str] = &[
    "gemini-3.8-flash",
    "gemini-3.7-flash",
    "gemini-3.6-flash",
    "gemini-3.5-flash",
    "gemini-3.5-flash-lite",
    "gemini-3.1-flash-lite",
    "gemini-3.1-pro-preview",
    "gemini-3-flash-preview",
];
const GEMINI_3_IMAGE: &[&str] = &[
    "gemini-nano-banana-2.1",
    "gemini-3.1-flash-image",
    "gemini-3.1-flash-lite-image",
    "gemini-3-pro-image",
];
const GEMINI_25: &[&str] = &[
    "gemini-2.5-pro",
    "gemini-2.5-flash",
    "gemini-2.5-flash-lite",
];

#[test]
fn gemini_3_families_never_receive_sampling_and_use_thinking_level() {
    for model in GEMINI_3_TEXT.iter().chain(GEMINI_3_IMAGE) {
        let cfg = build(model, sink(Some("high"), None));
        assert!(
            cfg.temperature.is_none(),
            "{model}: sampling is deprecated on Gemini 3.x"
        );
        assert!(cfg.top_p.is_none(), "{model}");
        assert!(cfg.top_k.is_none(), "{model}");
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_level.as_deref(), Some("HIGH"), "{model}");
        assert!(
            thinking.thinking_budget.is_none(),
            "{model}: thinkingBudget must not be sent with thinkingLevel"
        );
        assert_eq!(
            thinking.include_thoughts,
            Some(true),
            "{model}: summaries default on"
        );
        assert_eq!(cfg.max_output_tokens, Some(2048), "{model}");
    }
}

#[test]
fn gemini_25_families_keep_sampling_and_use_clamped_budgets() {
    for model in GEMINI_25 {
        let cfg = build(model, sink(None, Some(4096)));
        assert_eq!(cfg.temperature, Some(0.3), "{model}");
        assert_eq!(cfg.top_p, Some(0.8), "{model}");
        assert_eq!(cfg.top_k, Some(20), "{model}");
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_budget, Some(4096), "{model}");
        assert!(
            thinking.thinking_level.is_none(),
            "{model}: thinkingLevel errors on 2.5"
        );
    }
    // Range clamps.
    let budget = |model: &str, effort: Option<&str>, tokens: Option<usize>| {
        build(model, sink(effort, tokens))
            .thinking_config
            .and_then(|t| t.thinking_budget)
    };
    assert_eq!(
        budget("gemini-2.5-pro", None, Some(10)),
        Some(128),
        "Pro minimum is 128"
    );
    assert_eq!(
        budget("gemini-2.5-pro", Some("none"), None),
        Some(128),
        "Pro cannot disable thinking"
    );
    assert_eq!(budget("gemini-2.5-pro", None, Some(100_000)), Some(32_768));
    assert_eq!(
        budget("gemini-2.5-flash", Some("none"), None),
        Some(0),
        "Flash disables with 0"
    );
    assert_eq!(
        budget("gemini-2.5-flash", None, Some(100_000)),
        Some(24_576)
    );
    assert_eq!(
        budget("gemini-2.5-flash-lite", None, Some(100)),
        Some(512),
        "Flash-Lite minimum on-budget is 512"
    );
    assert_eq!(budget("gemini-2.5-flash-lite", Some("off"), None), Some(0));
    assert_eq!(
        budget("gemini-2.5-flash", Some("high"), None),
        Some(24_576),
        "effort approximates a budget on 2.5"
    );
    assert_eq!(budget("gemini-2.5-flash", Some("low"), None), Some(2_048));
    assert_eq!(
        budget("gemini-2.5-flash", Some("mystery"), None),
        None,
        "unknown effort sends nothing"
    );
    assert_eq!(
        budget("gemini-2.5-flash", Some("auto"), None),
        Some(-1),
        "auto is the dynamic budget"
    );
    assert_eq!(
        budget("gemini-2.5-pro", Some("ultra"), None),
        Some(32_768),
        "ultra = family maximum"
    );
    assert!(
        build("gemini-2.5-flash", sink(None, None))
            .thinking_config
            .is_none()
    );
}

#[test]
fn thinking_levels_are_clamped_per_family() {
    let level = |model: &str, effort: &str| {
        build(model, sink(Some(effort), None))
            .thinking_config
            .and_then(|t| t.thinking_level)
            .unwrap()
    };
    // minimal is rejected by 3.7 Flash, 3.8 Flash, and the Pro families.
    assert_eq!(level("gemini-3.7-flash", "minimal"), "LOW");
    assert_eq!(level("gemini-3.7-flash", "none"), "LOW");
    assert_eq!(level("gemini-3.8-flash", "minimal"), "LOW");
    assert_eq!(level("gemini-3.8-flash", "none"), "LOW");
    assert_eq!(level("gemini-3.8-flash", "ultra"), "HIGH");
    assert_eq!(
        level("gemini-3.9-flash", "minimal"),
        "LOW",
        "3.7+ Flash releases are assumed to keep rejecting minimal"
    );
    assert_eq!(level("gemini-3.1-pro-preview", "minimal"), "LOW");
    assert_eq!(level("gemini-3.6-flash", "minimal"), "MINIMAL");
    assert_eq!(
        level("gemini-3.6-flash", "none"),
        "MINIMAL",
        "thinking cannot be disabled on 3.x"
    );
    assert_eq!(level("gemini-3.5-flash", "max"), "HIGH");
    assert_eq!(level("gemini-3.5-flash", "xhigh"), "HIGH");
    // Nano Banana 2.1 (2026-10-06): minimal, medium (default), and high.
    assert_eq!(level("gemini-nano-banana-2.1", "minimal"), "MINIMAL");
    assert_eq!(level("gemini-nano-banana-2.1", "medium"), "MEDIUM");
    assert_eq!(level("gemini-nano-banana-2.1", "max"), "HIGH");
    assert!(["MINIMAL", "MEDIUM"].contains(&level("gemini-nano-banana-2.1", "low").as_str()));
    // Image models: minimal or high only.
    assert_eq!(level("gemini-3.1-flash-image", "low"), "MINIMAL");
    assert_eq!(level("gemini-3.1-flash-image", "medium"), "HIGH");
    assert_eq!(level("gemini-3.1-flash-lite-image", "minimal"), "MINIMAL");
    assert_eq!(
        level("gemini-3-pro-image", "minimal"),
        "HIGH",
        "3 Pro Image accepts HIGH only"
    );
    assert_eq!(level("gemini-3-pro-image", "low"), "HIGH");
    // ultra = the family's top level; aliases resolve; auto omits the level; custom values are forwarded upper-cased.
    assert_eq!(level("gemini-3.6-flash", "ultra"), "HIGH");
    assert_eq!(level("gemini-3.1-flash-image", "ultracode"), "HIGH");
    assert_eq!(level("gemini-3.7-flash", "extra_high"), "HIGH");
    assert!(
        build("gemini-3.6-flash", sink(Some("auto"), None))
            .thinking_config
            .unwrap()
            .thinking_level
            .is_none()
    );
    assert_eq!(
        level("gemini-3.6-flash", "deep_think_9000"),
        "DEEP_THINK_9000"
    );
    // Token budgets become levels on 3.x and still respect the family set.
    let from_tokens = |model: &str, tokens: usize| {
        build(model, sink(None, Some(tokens)))
            .thinking_config
            .and_then(|t| t.thinking_level)
            .unwrap()
    };
    assert_eq!(from_tokens("gemini-3.6-flash", 1000), "LOW");
    assert_eq!(from_tokens("gemini-3.6-flash", 8000), "MEDIUM");
    assert_eq!(from_tokens("gemini-3.1-flash-image", 8000), "HIGH");
}

#[test]
fn embedding_requests_carry_task_type_and_output_dimensionality() {
    use gaise_core::contracts::{GaiseEmbeddingTask, GaiseEmbeddingsRequest};
    use gaise_provider_vertexai::contracts::models::vertex_embed_request;
    let request = GaiseEmbeddingsRequest {
        model: "gemini-embedding-001".into(),
        input: OneOrMany::Many(vec!["a".into(), "b".into()]),
        task: Some(GaiseEmbeddingTask::Query),
        dimensions: Some(768),
        ..Default::default()
    };
    let (wire, resolved) = vertex_embed_request(&request);
    let json = serde_json::to_value(&wire).unwrap();
    assert_eq!(json["instances"][0]["task_type"], "RETRIEVAL_QUERY");
    assert_eq!(json["instances"][1]["task_type"], "RETRIEVAL_QUERY");
    assert_eq!(json["parameters"]["outputDimensionality"], 768);
    assert_eq!(json["parameters"]["autoTruncate"], true);
    assert!(resolved.single_input, "001 takes one text per call");
    assert!(
        resolved.normalize_locally,
        "001 leaves truncated vectors raw"
    );

    let embedding_2 = GaiseEmbeddingsRequest {
        model: "gemini-embedding-2".into(),
        ..request.clone()
    };
    let (wire, resolved) = vertex_embed_request(&embedding_2);
    let json = serde_json::to_value(&wire).unwrap();
    assert!(
        json["instances"][0].get("task_type").is_none(),
        "embedding-2 rejects task_type"
    );
    assert_eq!(
        json["instances"][0]["content"],
        "task: search result | query: a"
    );
    assert!(!resolved.single_input);
    assert!(!resolved.normalize_locally);

    // Legacy family: 768 ceiling, batched, task_type.
    let legacy = GaiseEmbeddingsRequest {
        model: "text-multilingual-embedding-002".into(),
        dimensions: Some(3072),
        ..request
    };
    let (wire, resolved) = vertex_embed_request(&legacy);
    let json = serde_json::to_value(&wire).unwrap();
    assert_eq!(json["parameters"]["outputDimensionality"], 768);
    assert_eq!(json["instances"][0]["task_type"], "RETRIEVAL_QUERY");
    assert!(!resolved.single_input);
}

#[test]
fn gemini_4_ids_get_the_gemini_3_controls_without_minimal() {
    // Gemini 4 Argon (GA 2026-10-13) accepts thinkingLevel LOW / MEDIUM / HIGH,
    // rejects MINIMAL and thinkingBudget, and ignores sampling. Any
    // `gemini-<major>` id with major >= 3 uses thinkingLevel and never
    // sampling, and MINIMAL clamps to LOW. Gemma and other ids are unaffected.
    for model in ["gemini-4-argon", "gemini-4.1-flash", "gemini-4"] {
        let cfg = build(model, sink(Some("minimal"), None));
        assert!(
            cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
            "{model}"
        );
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_level.as_deref(), Some("LOW"), "{model}");
        assert!(thinking.thinking_budget.is_none(), "{model}");
    }
    let cfg = build("gemini-2.5-flash", sink(None, Some(4096)));
    assert!(cfg.temperature.is_some(), "2.5 keeps sampling");
    for (model, major) in [
        ("gemini-4-argon", Some(4)),
        ("gemini-3.8-flash", Some(3)),
        ("gemini-2.5-pro", Some(2)),
        ("gemini-embedding-2", None),
        ("gemini-omni-flash-preview", None),
        ("gemma-4", None),
    ] {
        assert_eq!(gemini_major_version(model), major, "{model}");
    }
}

#[test]
fn gemini_4_argon_maps_a_token_budget_to_a_level() {
    // Argon returns 400 for thinkingBudget, so a manual budget becomes a level.
    for model in ["gemini-4-argon", "gemini-4-argon-cyber-permissive"] {
        let cfg = build(model, sink(None, Some(4096)));
        let thinking = cfg.thinking_config.expect("thinking config");
        assert!(thinking.thinking_budget.is_none(), "{model}");
        assert!(
            matches!(
                thinking.thinking_level.as_deref(),
                Some("LOW" | "MEDIUM" | "HIGH")
            ),
            "{model}: {:?}",
            thinking.thinking_level
        );
        assert!(cfg.temperature.is_none(), "{model}");
    }
}

#[test]
fn gemini_robotics_er_2_uses_thinking_level_with_minimal_and_no_sampling() {
    // Gemini Robotics ER 2 (preview; thinking pages audited 2026-11-08)
    // accepts thinkingLevel MINIMAL, LOW, MEDIUM, HIGH. The id has no version
    // number, so without its own rule it fell to the 2.5 budget path.
    for model in [
        "gemini-robotics-er-2-preview",
        "gemini-robotics-er-2-streaming-preview",
    ] {
        let cfg = build(model, sink(Some("minimal"), None));
        assert!(
            cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
            "{model}"
        );
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(
            thinking.thinking_level.as_deref(),
            Some("MINIMAL"),
            "{model}"
        );
        assert!(thinking.thinking_budget.is_none(), "{model}");

        let cfg = build(model, sink(None, Some(30_000)));
        let thinking = cfg.thinking_config.expect("thinking config");
        assert!(thinking.thinking_budget.is_none(), "{model}");
        assert_eq!(thinking.thinking_level.as_deref(), Some("HIGH"), "{model}");
    }
    assert_eq!(gemini_major_version("gemini-robotics-er-2-preview"), None);
}

#[test]
fn gemini_4_hydrogen_accepts_xhigh_and_other_gemini_4_ids_stop_at_high() {
    // Gemini 4 Hydrogen (GA 2026-11-12; thinking pages audited 2026-11-14)
    // accepts thinkingLevel LOW, MEDIUM, HIGH, XHIGH (default HIGH) and
    // rejects MINIMAL. Argon and Carbon (GA 2026-11-10) stop at HIGH.
    use gaise_provider_vertexai::contracts::models::thinking_levels_for;
    assert_eq!(
        thinking_levels_for("gemini-4-hydrogen"),
        ["LOW", "MEDIUM", "HIGH", "XHIGH"]
    );
    for (effort, level) in [
        ("none", "LOW"),
        ("minimal", "LOW"),
        ("medium", "MEDIUM"),
        ("high", "HIGH"),
        ("xhigh", "XHIGH"),
        ("max", "XHIGH"),
    ] {
        let cfg = build("gemini-4-hydrogen", sink(Some(effort), None));
        assert!(
            cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
            "{effort}"
        );
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_level.as_deref(), Some(level), "{effort}");
        assert!(thinking.thinking_budget.is_none(), "{effort}");
    }
    // A token budget still maps to LOW / MEDIUM / HIGH, never XHIGH.
    let cfg = build("gemini-4-hydrogen", sink(None, Some(30_000)));
    let thinking = cfg.thinking_config.expect("thinking config");
    assert!(thinking.thinking_budget.is_none());
    assert_eq!(thinking.thinking_level.as_deref(), Some("HIGH"));

    for model in [
        "gemini-4-carbon",
        "gemini-4-carbon-cyber-permissive",
        "gemini-4-argon",
    ] {
        assert_eq!(thinking_levels_for(model), ["LOW", "MEDIUM", "HIGH"]);
        for (effort, level) in [("minimal", "LOW"), ("xhigh", "HIGH"), ("max", "HIGH")] {
            let cfg = build(model, sink(Some(effort), None));
            assert!(
                cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
                "{model}"
            );
            let thinking = cfg.thinking_config.expect("thinking config");
            assert_eq!(
                thinking.thinking_level.as_deref(),
                Some(level),
                "{model} {effort}"
            );
            assert!(thinking.thinking_budget.is_none(), "{model}");
        }
    }
}

#[test]
fn gemini_4_neon_accepts_xhigh_like_hydrogen() {
    // Gemini 4 Neon (GA 2026-11-18 on the Gemini API and Vertex AI; audited
    // 2026-11-21) accepts thinkingLevel LOW, MEDIUM, HIGH, XHIGH (default
    // HIGH), rejects MINIMAL and thinking_budget, and ignores sampling.
    use gaise_provider_vertexai::contracts::models::thinking_levels_for;
    assert_eq!(
        thinking_levels_for("gemini-4-neon"),
        ["LOW", "MEDIUM", "HIGH", "XHIGH"]
    );
    // Gemini 4 Neon for cyber (GA 2026-11-23, Fairwind allowlist; audited
    // 2026-11-24) has the same thinking levels through the Neon prefix rule.
    assert_eq!(
        thinking_levels_for("gemini-4-neon-cyber-permissive"),
        ["LOW", "MEDIUM", "HIGH", "XHIGH"]
    );
    let cfg = build("gemini-4-neon-cyber-permissive", sink(Some("max"), None));
    assert!(cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none());
    assert_eq!(
        cfg.thinking_config
            .expect("thinking config")
            .thinking_level
            .as_deref(),
        Some("XHIGH")
    );
    for (effort, level) in [
        ("none", "LOW"),
        ("minimal", "LOW"),
        ("low", "LOW"),
        ("medium", "MEDIUM"),
        ("high", "HIGH"),
        ("xhigh", "XHIGH"),
        ("max", "XHIGH"),
    ] {
        let cfg = build("gemini-4-neon", sink(Some(effort), None));
        assert!(
            cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
            "{effort}"
        );
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_level.as_deref(), Some(level), "{effort}");
        assert!(thinking.thinking_budget.is_none(), "{effort}");
    }
    // A token budget maps to a level, never to thinking_budget.
    let cfg = build("gemini-4-neon", sink(None, Some(30_000)));
    let thinking = cfg.thinking_config.expect("thinking config");
    assert!(thinking.thinking_budget.is_none());
    assert_eq!(thinking.thinking_level.as_deref(), Some("HIGH"));
}

#[test]
fn gemini_helium_takes_minimal_through_xhigh_and_no_sampling() {
    // Gemini Helium (GA 2026-12-18; audited 2026-12-20) carries no version
    // number. The thinking pages list MINIMAL, LOW, MEDIUM, HIGH (default),
    // XHIGH; thinking_budget is deprecated (400 on Vertex AI) and sampling is
    // ignored. Before 5.16.0 the id fell through to the unknown-family path,
    // which sent sampling and a raw thinkingBudget.
    use gaise_provider_vertexai::contracts::models::{
        model_uses_fixed_sampling, model_uses_thinking_level, thinking_levels_for,
    };
    for model in ["gemini-helium", "models/gemini-helium"] {
        assert!(model_uses_thinking_level(model), "{model}");
        assert!(model_uses_fixed_sampling(model), "{model}");
        assert_eq!(
            thinking_levels_for(model),
            ["MINIMAL", "LOW", "MEDIUM", "HIGH", "XHIGH"],
            "{model}"
        );
    }
    for (effort, level) in [
        ("none", "MINIMAL"),
        ("minimal", "MINIMAL"),
        ("low", "LOW"),
        ("medium", "MEDIUM"),
        ("high", "HIGH"),
        ("xhigh", "XHIGH"),
        ("max", "XHIGH"),
    ] {
        let cfg = build("gemini-helium", sink(Some(effort), None));
        assert!(
            cfg.temperature.is_none() && cfg.top_p.is_none() && cfg.top_k.is_none(),
            "{effort}"
        );
        let thinking = cfg.thinking_config.expect("thinking config");
        assert_eq!(thinking.thinking_level.as_deref(), Some(level), "{effort}");
        assert!(thinking.thinking_budget.is_none(), "{effort}");
    }
    // A token budget maps to a level, never to thinkingBudget.
    let cfg = build("gemini-helium", sink(None, Some(30_000)));
    let thinking = cfg.thinking_config.expect("thinking config");
    assert!(thinking.thinking_budget.is_none());
    assert_eq!(thinking.thinking_level.as_deref(), Some("HIGH"));
}
