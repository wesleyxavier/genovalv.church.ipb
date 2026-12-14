//! Runner de migrations. Único teste deste binário: ele recria o banco de teste.

mod common;

use common::{db, migrate};
use genova_core::application::ports::Stmt;
use serde_json::json;

const VERSOES: [&str; 4] = [
    "0001_schema_inicial_strict",
    "0002_indices_e_seed_inicial",
    "0003_vinculos_e_invariantes",
    "0004_telas_design",
];

async fn coluna(sql: &str) -> Vec<String> {
    let result = db().query(Stmt::new(sql)).await.expect("select");
    result
        .rows
        .iter()
        .map(|r| r.text("v").expect("v"))
        .collect()
}

/// Remove todos os objetos em um único stream, sem a ordem das chaves estrangeiras.
async fn esvaziar() {
    let tabelas = coluna(
        "SELECT name AS v FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .await;
    let drops: String = tabelas
        .iter()
        .map(|t| format!("DROP TABLE IF EXISTS {t};"))
        .collect();
    let sql = format!("PRAGMA foreign_keys = OFF; {drops} PRAGMA foreign_keys = ON;");
    let body = json!({ "requests": [{ "type": "sequence", "sql": sql }, { "type": "close" }] })
        .to_string();
    let response = reqwest::Client::new()
        .post(format!("{}/v2/pipeline", common::url()))
        .header("content-type", "application/json")
        .body(body)
        .send()
        .await
        .expect("drop");
    let text = response.text().await.expect("texto");
    assert!(!text.contains("\"type\":\"error\""), "{text}");
}

#[tokio::test(flavor = "current_thread")]
async fn aplica_uma_vez_e_desfaz_migration_com_erro() {
    esvaziar().await;

    // Banco vazio: todas são aplicadas e registradas, em ordem.
    let out = migrate(None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let registro = "SELECT version AS v FROM _schema_migrations ORDER BY version";
    assert_eq!(coluna(registro).await, VERSOES);

    // Reexecução: nada é reaplicado.
    let out = migrate(None);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("aplicadas: 0"));
    assert_eq!(coluna(registro).await, VERSOES);

    // Migration com erro: nenhuma alteração parcial e código de saída 1.
    let dir = std::env::temp_dir().join(format!("mig-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(
        dir.join("9999_com_erro.sql"),
        "CREATE TABLE parcial (id TEXT) STRICT;\nINSERT INTO nao_existe VALUES (1);",
    )
    .expect("sql");
    let out = migrate(dir.to_str());
    std::fs::remove_dir_all(&dir).expect("limpeza");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("9999_com_erro"));
    assert_eq!(coluna(registro).await, VERSOES);
    let parcial = "SELECT name AS v FROM sqlite_master WHERE name = 'parcial'";
    assert!(coluna(parcial).await.is_empty());

    // Seed da igreja padrão.
    let fundos = "SELECT codigo AS v FROM fundos ORDER BY codigo";
    assert_eq!(coluna(fundos).await, ["CONSTRUCAO", "GERAL", "MISSOES"]);
    let admin = "SELECT perfil AS v FROM membros WHERE id = '01930000-0000-7000-8000-000000000002'";
    assert_eq!(coluna(admin).await, ["Admin"]);
}
