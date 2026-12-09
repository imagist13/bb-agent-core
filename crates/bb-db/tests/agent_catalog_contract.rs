use bb_db::{IAgentMetadataRepository, SqliteAgentMetadataRepository, init_database_memory};
use serde::Deserialize;

#[derive(Deserialize)]
struct AgentCatalogContract {
    required_builtins: Vec<RequiredBuiltin>,
}

#[derive(Deserialize)]
struct RequiredBuiltin {
    id: String,
    backend: Option<String>,
    agent_type: String,
}

#[tokio::test]
async fn required_builtin_agent_catalog_matches_contract() {
    let contract: AgentCatalogContract =
        serde_json::from_str(include_str!("../../bb-app/assets/agent-catalog-contract.json")).unwrap();
    let db = init_database_memory().await.unwrap();
    let repo = SqliteAgentMetadataRepository::new(db.pool().clone());
    let rows = repo.list_all().await.unwrap();

    for required in contract.required_builtins {
        let row = rows
            .iter()
            .find(|row| row.id == required.id)
            .unwrap_or_else(|| panic!("missing required builtin agent {}", required.id));
        assert_eq!(row.backend, required.backend, "backend contract for {}", required.id);
        assert_eq!(
            row.agent_type, required.agent_type,
            "agent type contract for {}",
            required.id
        );
    }
}
