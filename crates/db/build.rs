use std::path::PathBuf;

use sqlx::Connection;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};

const MIGRATION_SETS: &[&str] = &["home", "daemon"];

fn main() {
    println!("cargo:rerun-if-changed=migrations");

    let manifest_dir =
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let schema = out_dir.join("schema.db");
    let _ = std::fs::remove_file(&schema);

    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("tokio runtime")
        .block_on(async {
            let options = SqliteConnectOptions::new()
                .filename(&schema)
                .create_if_missing(true);
            let mut connection = SqliteConnection::connect_with(&options).await?;
            for set in MIGRATION_SETS {
                Migrator::new(manifest_dir.join("migrations").join(set).as_path())
                    .await?
                    .set_ignore_missing(true)
                    .run(&mut connection)
                    .await?;
            }
            connection.close().await?;
            Ok::<_, Box<dyn std::error::Error>>(())
        })
        .expect("failed to build the schema database from migrations");

    println!("cargo:rustc-env=DATABASE_URL=sqlite:{}", schema.display());
}
