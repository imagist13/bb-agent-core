use bb_db::{IAgentMetadataRepository, SqliteAgentMetadataRepository, init_database_memory};

/// Migration 038: the builtin bbrs agent (bbdev, seed id `632f31d2`)
/// carries a constructed at-turn fork capability — the same shape 036 wrote
/// for codex (turn anchors are stamped by the bbrs manager + engine).
#[tokio::test]
async fn bbrs_builtin_agent_declares_at_turn_fork_capability() {
    let db = init_database_memory().await.unwrap();
    let repo = SqliteAgentMetadataRepository::new(db.pool().clone());

    let bbrs = repo.get("632f31d2").await.unwrap().expect("seeded bbdev row");
    assert_eq!(bbrs.agent_type, "bbrs");
    assert_eq!(bbrs.backend, None, "bbrs resolves by agent_type, not backend");

    let capabilities: serde_json::Value =
        serde_json::from_str(bbrs.agent_capabilities.as_deref().expect("constructed capabilities")).unwrap();
    assert_eq!(
        capabilities["session_capabilities"]["fork"],
        serde_json::json!({"at_turn": true}),
        "at-turn fork: anchors are stamped on bbrs rows and session messages"
    );
}
