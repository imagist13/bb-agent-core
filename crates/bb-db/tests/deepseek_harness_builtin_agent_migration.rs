//! Migration 049 seeds DeepSeek Harness as a direct `dsh` ACP agent.

use bb_db::{IAgentMetadataRepository, SqliteAgentMetadataRepository, init_database_memory};

const BACKEND: &str = "deepseek-harness";

#[tokio::test]
async fn seeds_deepseek_harness_as_a_direct_acp_agent() {
    let db = init_database_memory().await.unwrap();
    let repo = SqliteAgentMetadataRepository::new(db.pool().clone());

    let row = repo
        .find_builtin_by_backend(BACKEND)
        .await
        .unwrap()
        .expect("deepseek-harness is seeded by migration 049");

    assert_eq!(row.id, "5efff482");
    assert_eq!(row.user_id, None, "builtin rows are machine-level");
    assert_eq!(row.name, "DeepSeek Harness");
    assert_eq!(row.agent_type, "acp");
    assert_eq!(row.agent_source, "builtin");
    assert!(row.enabled);
    assert_eq!(
        row.icon.as_deref(),
        Some("/api/assets/logos/ai-major/deepseek-harness.svg")
    );
    assert_eq!(row.command.as_deref(), Some("dsh"));
    assert_eq!(row.args.as_deref(), Some(r#"["--profile","acp"]"#));
    assert_eq!(row.env.as_deref(), Some("[]"));
    assert_eq!(
        row.native_skills_dirs.as_deref(),
        Some(r#"[".dsh/skills",".agents/skills"]"#)
    );
}

#[tokio::test]
async fn stores_the_probed_handshake_without_inventing_unsupported_features() {
    let db = init_database_memory().await.unwrap();
    let repo = SqliteAgentMetadataRepository::new(db.pool().clone());

    let row = repo
        .find_builtin_by_backend(BACKEND)
        .await
        .unwrap()
        .expect("deepseek-harness is seeded");

    let caps: serde_json::Value =
        serde_json::from_str(row.agent_capabilities.as_deref().expect("agent_capabilities")).unwrap();
    assert_eq!(caps["mcp_capabilities"]["http"], true);
    assert_eq!(caps["prompt_capabilities"]["image"], false);
    assert_eq!(caps["prompt_capabilities"]["audio"], false);
    assert_eq!(caps["prompt_capabilities"]["embedded_context"], false);
    assert!(caps["session_capabilities"].get("list").is_some());
    assert!(caps["session_capabilities"].get("resume").is_some());
    assert!(caps["session_capabilities"].get("close").is_some());

    assert_eq!(
        row.auth_methods, None,
        "initialize advertised no authentication methods"
    );
    assert_eq!(
        row.yolo_id, None,
        "dsh exposes configuration options, not an ACP session mode"
    );

    let policy: serde_json::Value =
        serde_json::from_str(row.behavior_policy.as_deref().expect("behavior_policy")).unwrap();
    assert_eq!(policy["supports_side_question"], false);
}
