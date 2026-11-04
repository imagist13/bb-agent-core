use std::borrow::Cow;
use std::path::Path;

use sqlx::Row;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqlitePoolOptions;

/// Apply every migration up to `max_version` so pre-rename data can be seeded.
async fn run_migrations_through(pool: &sqlx::SqlitePool, max_version: i64) {
    // Same pragmas the production migrator sets before replaying history:
    // legacy ALTER TABLE keeps RENAME from rewriting foreign keys in the
    // table-rebuild migrations (002, 013, 030).
    sqlx::query("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON")
        .execute(pool)
        .await
        .unwrap();
    let full = Migrator::new(Path::new("migrations")).await.unwrap();
    let migrations = full
        .migrations
        .iter()
        .filter(|migration| migration.version <= max_version)
        .cloned()
        .collect::<Vec<_>>();
    let migrator = Migrator {
        migrations: Cow::Owned(migrations),
        ignore_missing: false,
        locking: true,
        no_tx: false,
    };
    migrator.run(pool).await.unwrap();
    sqlx::query("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF")
        .execute(pool)
        .await
        .unwrap();
}

async fn run_migration(pool: &sqlx::SqlitePool, version: i64) {
    let full = Migrator::new(Path::new("migrations")).await.unwrap();
    let migrations = full
        .migrations
        .iter()
        .filter(|migration| migration.version == version)
        .cloned()
        .collect::<Vec<_>>();
    let migrator = Migrator {
        migrations: Cow::Owned(migrations),
        ignore_missing: true,
        locking: true,
        no_tx: false,
    };
    migrator.run(pool).await.unwrap();
}

/// Migration 046 + 047: the built-in engine identity is rewritten in every
/// persisted payload. Runtime parsing accepts `bbrs` only, so a database that
/// still carries `aionrs` after upgrading would lose its built-in conversations.
#[tokio::test]
async fn builtin_engine_rows_and_payloads_are_rewritten_to_bbrs() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    run_migrations_through(&pool, 45).await;

    // The seed row created by migration 001 still carries the old identity at
    // this point, which is exactly the state an existing install upgrades from.
    let seeded: String = sqlx::query("SELECT agent_type FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(seeded, "aionrs");

    // `ensure_system_user` runs after migrations during a normal boot; the
    // replay here stops at 45, so seed the owner row the FK needs.
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, created_at, updated_at)
         VALUES ('system_default_user', 'system', '', 1, 1)",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO conversations (id, user_id, name, type, extra, status, created_at, updated_at)
         VALUES ('conv-old', 'system_default_user', 'Old', 'aionrs', '{}', 'pending', 1, 1)",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO messages (id, conversation_id, type, content, created_at)
         VALUES ('msg-old', 'conv-old', 'user', 'look\n\n[[AION_FILES]]\nuploads/a.png', 1)",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO teams (id, user_id, name, workspace, workspace_mode, agents, lead_agent_id, agents_version, created_at, updated_at)
         VALUES ('team-old', 'system_default_user', 'Old Team', '', 'shared',
                 '[{\"slot_id\":\"s1\",\"backend\":\"aionrs\",\"conversation_type\":\"aionrs\"}]',
                 's1', '1.0.1', 1, 1)",
    )
    .execute(&pool)
    .await
    .unwrap();

    run_migration(&pool, 46).await;
    run_migration(&pool, 47).await;
    run_migration(&pool, 48).await;

    let agent_type: String = sqlx::query("SELECT agent_type FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(agent_type, "bbrs");

    let icon: String = sqlx::query("SELECT icon FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(icon, "/api/assets/logos/brand/bbrs.svg");

    let skills_dirs: String = sqlx::query("SELECT native_skills_dirs FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(skills_dirs, r#"[".bbrs/skills"]"#);

    // The management UI renders `agent_metadata.name` verbatim, so the seed
    // label has to move with the identity (migration 048).
    let name: String = sqlx::query("SELECT name FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(name, "bbdev");

    let conversation_type: String = sqlx::query("SELECT type FROM conversations WHERE id = 'conv-old'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(conversation_type, "bbrs");

    let content: String = sqlx::query("SELECT content FROM messages WHERE id = 'msg-old'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(content, "look\n\n[[BB_FILES]]\nuploads/a.png");

    let agents: String = sqlx::query("SELECT agents FROM teams WHERE id = 'team-old'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(
        agents,
        r#"[{"slot_id":"s1","backend":"bbrs","conversation_type":"bbrs"}]"#
    );
}
