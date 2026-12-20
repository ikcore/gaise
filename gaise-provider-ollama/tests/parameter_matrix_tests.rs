//! `think` mapping per model family through the canonical reasoning vocabulary.

use gaise_core::contracts::GaiseGenerationConfig;
use gaise_provider_ollama::contracts::models::OllamaThink;
use gaise_provider_ollama::ollama_client::ollama_think;

fn think(model: &str, effort: Option<&str>, tokens: Option<usize>) -> Option<serde_json::Value> {
    let config = GaiseGenerationConfig {
        thinking_effort: effort.map(str::to_string),
        thinking_tokens: tokens,
        ..Default::default()
    };
    ollama_think(model, &config).map(|t: OllamaThink| serde_json::to_value(t).unwrap())
}

#[test]
fn gpt_oss_takes_levels_and_other_models_take_booleans() {
    assert_eq!(think("gpt-oss:20b", Some("low"), None), Some("low".into()));
    assert_eq!(
        think("gpt-oss:20b", Some("minimal"), None),
        Some("low".into())
    );
    assert_eq!(
        think("gpt-oss:20b", Some("xhigh"), None),
        Some("high".into())
    );
    assert_eq!(
        think("gpt-oss:20b", Some("ultra"), None),
        Some("high".into())
    );
    assert_eq!(
        think("gpt-oss:20b", Some("maximum"), None),
        Some("high".into())
    );
    assert_eq!(think("gpt-oss:20b", Some("none"), None), Some(false.into()));
    assert_eq!(think("gpt-oss:20b", Some("auto"), None), Some(true.into()));
    assert_eq!(
        think("gpt-oss:20b", Some("deep"), None),
        Some("deep".into()),
        "custom forwarded"
    );
    assert_eq!(
        think("gpt-oss:20b", None, Some(2048)),
        Some("medium".into())
    );
    assert_eq!(think("gpt-oss:20b", None, Some(0)), Some(false.into()));

    assert_eq!(think("qwen3:8b", Some("high"), None), Some(true.into()));
    assert_eq!(think("qwen3:8b", Some("off"), None), Some(false.into()));
    assert_eq!(think("qwen3:8b", Some("auto"), None), Some(true.into()));
    assert_eq!(think("qwen3:8b", None, Some(512)), Some(true.into()));
    assert_eq!(think("qwen3:8b", None, None), None);
}

#[test]
fn embedding_requests_apply_family_prefixes_and_dimension_rules() {
    use gaise_core::contracts::{GaiseEmbeddingTask, GaiseEmbeddingsRequest, OneOrMany};
    use gaise_provider_ollama::ollama_client::ollama_embed_request;
    let req =
        |model: &str, task: Option<GaiseEmbeddingTask>, dims: Option<u32>| GaiseEmbeddingsRequest {
            model: model.into(),
            input: OneOrMany::Many(vec!["alpha".into(), "beta".into()]),
            task,
            dimensions: dims,
            ..Default::default()
        };
    let body = |r: &GaiseEmbeddingsRequest| {
        let (wire, resolved) = ollama_embed_request(r);
        (serde_json::to_value(wire).unwrap(), resolved)
    };

    // EmbeddingGemma: Google instruction convention, discrete Matryoshka sizes.
    let (json, resolved) = body(&req(
        "embeddinggemma:latest",
        Some(GaiseEmbeddingTask::Query),
        Some(300),
    ));
    assert_eq!(json["input"][0], "task: search result | query: alpha");
    assert_eq!(json["dimensions"], 256);
    assert_eq!(json["truncate"], true);
    assert!(!resolved.normalize_locally, "Ollama normalizes its output");
    let (json, _) = body(&req(
        "embeddinggemma",
        Some(GaiseEmbeddingTask::Document),
        None,
    ));
    assert_eq!(
        json["input"][1], "title: none | text: beta",
        "untagged name resolves"
    );

    // nomic: side prefixes, 64-768 range.
    let (json, _) = body(&req(
        "nomic-embed-text:v1.5",
        Some(GaiseEmbeddingTask::Query),
        Some(32),
    ));
    assert_eq!(json["input"][0], "search_query: alpha");
    assert_eq!(json["dimensions"], 64);
    let (json, _) = body(&req(
        "nomic-embed-text:latest",
        Some(GaiseEmbeddingTask::Clustering),
        None,
    ));
    assert_eq!(json["input"][0], "clustering: alpha");

    // mxbai: instruction on queries only; fixed size drops dimensions.
    let (json, _) = body(&req(
        "mxbai-embed-large:latest",
        Some(GaiseEmbeddingTask::Query),
        Some(256),
    ));
    assert_eq!(
        json["input"][0],
        "Represent this sentence for searching relevant passages: alpha"
    );
    assert!(json.get("dimensions").is_none(), "fixed-size model");
    let (json, _) = body(&req(
        "mxbai-embed-large:latest",
        Some(GaiseEmbeddingTask::Document),
        None,
    ));
    assert_eq!(json["input"][0], "alpha");

    // Qwen3 / Arctic 2 query instructions.
    let (json, _) = body(&req(
        "qwen3-embedding:4b",
        Some(GaiseEmbeddingTask::Query),
        Some(8000),
    ));
    assert!(
        json["input"][0]
            .as_str()
            .unwrap()
            .starts_with("Instruct: Given a web search query")
    );
    assert!(
        json["input"][0]
            .as_str()
            .unwrap()
            .ends_with("\nQuery:alpha")
    );
    assert_eq!(json["dimensions"], 4096);
    let (json, _) = body(&req(
        "snowflake-arctic-embed2:latest",
        Some(GaiseEmbeddingTask::Query),
        Some(300),
    ));
    assert_eq!(json["input"][0], "query: alpha");
    assert_eq!(json["dimensions"], 256);

    // No task, no prefix; families without a convention are untouched.
    let (json, _) = body(&req("nomic-embed-text:latest", None, None));
    assert_eq!(json["input"][0], "alpha");
    let (json, _) = body(&req(
        "bge-m3:latest",
        Some(GaiseEmbeddingTask::Query),
        Some(512),
    ));
    assert_eq!(json["input"][0], "alpha");
    assert!(json.get("dimensions").is_none());

    // Unknown tag: pass-through.
    let (json, resolved) = body(&req(
        "my-custom-embed:latest",
        Some(GaiseEmbeddingTask::Query),
        Some(123),
    ));
    assert_eq!(json["input"][0], "alpha");
    assert_eq!(json["dimensions"], 123);
    assert!(!resolved.normalize_locally);
}

#[test]
fn glm_5_4_takes_levels() {
    // GLM 5.4 (cloud tag, library date 2026-12-01): /api/show on ollama.com
    // reports think values low / high / max (default max) and no false.
    // Before 5.13.0 the id fell through to the boolean toggle, which lost
    // the effort level.
    assert_eq!(
        think("glm-5.4:cloud", Some("low"), None),
        Some("low".into())
    );
    assert_eq!(
        think("glm-5.4:cloud", Some("medium"), None),
        Some("high".into())
    );
    assert_eq!(
        think("glm-5.4:cloud", Some("max"), None),
        Some("max".into())
    );
    assert_eq!(
        think("glm-5.4:cloud", Some("none"), None),
        Some(false.into())
    );
    assert_eq!(
        think("glm-5.4:cloud", None, Some(4096)),
        Some("high".into())
    );
    // Flint 1.1 (2026-12-02) publishes no think values: boolean toggle.
    assert_eq!(
        think("flint-1.1:latest", Some("high"), None),
        Some(true.into())
    );
}

#[test]
fn glm_5_3_and_granite_4_2_take_levels() {
    // GLM 5.3 / GLM 5.3 Flash library pages (2026-08-28): reasoning_effort
    // low / high / max, Flash always on. Granite 4.2: reasoning_effort
    // low / high. Ollama accepts only low/medium/high/max as strings.
    assert_eq!(
        think("glm-5.3:cloud", Some("max"), None),
        Some("max".into())
    );
    assert_eq!(
        think("glm-5.3-flash:cloud", Some("medium"), None),
        Some("high".into())
    );
    assert_eq!(
        think("glm-5.3:cloud", Some("xhigh"), None),
        Some("max".into())
    );
    assert_eq!(
        think("glm-5.3:cloud", Some("none"), None),
        Some(false.into())
    );
    assert_eq!(
        think("glm-5.3:cloud", Some("auto"), None),
        Some(true.into())
    );
    assert_eq!(
        think("glm-5.3:cloud", None, Some(4096)),
        Some("high".into())
    );
    assert_eq!(
        think("granite4.2:8b", Some("medium"), None),
        Some("high".into())
    );
    assert_eq!(
        think("granite4.2:8b", Some("max"), None),
        Some("high".into())
    );
    assert_eq!(
        think("granite4.2:8b", Some("low"), None),
        Some("low".into())
    );
    assert_eq!(
        think("granite4.2:8b", None, Some(2048)),
        Some("high".into())
    );
    // Families without documented levels keep the boolean form.
    assert_eq!(
        think("laguna-xs-2.1", Some("high"), None),
        Some(true.into())
    );
    assert_eq!(
        think("deepseek-v4.1-flash:cloud", Some("max"), None),
        Some(true.into())
    );
}

#[test]
fn inkling_2_small_takes_levels_and_its_neighbours_keep_booleans() {
    // Inkling 2 Small (cloud tag, 2026-11-12): /api/show on ollama.com
    // reports think values false, low, medium, high, max (default high).
    for (effort, expected) in [
        ("low", "low"),
        ("medium", "medium"),
        ("high", "high"),
        ("xhigh", "max"),
        ("max", "max"),
    ] {
        assert_eq!(
            think("inkling-2-small:cloud", Some(effort), None),
            Some(expected.into()),
            "{effort}"
        );
    }
    assert_eq!(
        think("inkling-2-small:cloud", Some("none"), None),
        Some(false.into())
    );
    assert_eq!(
        think("inkling-2-small:cloud", Some("auto"), None),
        Some(true.into())
    );
    assert_eq!(
        think("inkling-2-small:cloud", None, Some(4096)),
        Some("high".into())
    );
    assert_eq!(
        think("inkling-2-small:cloud", None, Some(0)),
        Some(false.into())
    );
    // Families registered in the same audit keep the boolean form, as do
    // existing ids whose requests must not change.
    for model in [
        "ripple-preview:65b",
        // Inkling 2 Mini (local, 2026-11-20) publishes no /api/show values.
        "inkling-2-mini:26b-a5b",
        // Hy 4 (cloud, 2026-11-19): /api/show reports think values false, true.
        "hy4:cloud",
        "mimo-v2.6-pro:cloud",
        "mimo-v2.6-flash:cloud",
        "kimi-k3.1-pro:cloud",
    ] {
        assert_eq!(
            think(model, Some("high"), None),
            Some(true.into()),
            "{model}"
        );
        assert_eq!(
            think(model, Some("none"), None),
            Some(false.into()),
            "{model}"
        );
    }
}

#[test]
fn qwen4_takes_levels_and_its_neighbours_keep_booleans() {
    // Qwen 4 (Ollama v0.40.21, 2026-12-04): the library page documents think
    // levels xhigh, high (default), low, and off. Before 5.14.0 the id fell
    // through to the boolean toggle, so low and xhigh were unreachable.
    for (effort, expected) in [
        ("low", "low"),
        ("medium", "high"),
        ("high", "high"),
        ("xhigh", "xhigh"),
        ("max", "xhigh"),
    ] {
        assert_eq!(
            think("qwen4:35b-a3b", Some(effort), None),
            Some(expected.into()),
            "{effort}"
        );
    }
    assert_eq!(think("qwen4", Some("none"), None), Some(false.into()));
    assert_eq!(think("qwen4:latest", None, Some(4096)), Some("high".into()));
    // Families registered in the same audit, and older Qwen ids, keep the
    // boolean form.
    for model in ["medgemma2:e4b", "ergo:cloud", "qwen3.8:27b", "qwen3:8b"] {
        assert_eq!(
            think(model, Some("low"), None),
            Some(true.into()),
            "{model}"
        );
    }
}

#[test]
fn mistral_5_and_muse_glimmer_1_5_take_levels_and_glimmer_1_0_keeps_booleans() {
    // Mistral 5 Flash / Nano (Ollama v0.40.25, 2026-12-19): low, high
    // (default), max; Muse Glimmer 1.5 (same release): low, medium, high,
    // xhigh. Before 5.16.0 both fell through to the boolean toggle.
    for model in ["mistral-5-flash:latest", "mistral-5-nano"] {
        for (effort, expected) in [
            ("low", "low"),
            ("medium", "high"),
            ("high", "high"),
            ("xhigh", "max"),
            ("max", "max"),
        ] {
            assert_eq!(
                think(model, Some(effort), None),
                Some(expected.into()),
                "{model} {effort}"
            );
        }
        assert_eq!(think(model, None, Some(4096)), Some("high".into()));
    }
    for (effort, expected) in [
        ("minimal", "low"),
        ("low", "low"),
        ("medium", "medium"),
        ("high", "high"),
        ("xhigh", "xhigh"),
        ("max", "xhigh"),
    ] {
        assert_eq!(
            think("muse-glimmer-1.5:30b", Some(effort), None),
            Some(expected.into()),
            "{effort}"
        );
    }
    assert_eq!(
        think("muse-glimmer-1.5", Some("none"), None),
        Some(false.into())
    );
    // Muse Glimmer 1.0 and the older Mistral families keep the boolean form.
    for model in ["muse-glimmer:latest", "mistral-small3.2:24b", "mistral:7b"] {
        assert_eq!(
            think(model, Some("low"), None),
            Some(true.into()),
            "{model}"
        );
    }
}
