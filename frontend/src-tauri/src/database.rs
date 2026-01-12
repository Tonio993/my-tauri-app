use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbBackend, Statement};
use sea_orm_migration::MigratorTrait;
use std::env;

use migration::Migrator;

/**
 * Initialize the SQLite database and run migrations.
 */
pub async fn init_database() -> anyhow::Result<DatabaseConnection> {
    
    // Determine the path for the SQLite database file
    let exe_path = env::current_exe()?;
    let exe_dir = exe_path.parent()
        .ok_or_else(|| anyhow::anyhow!("Failed to get executable directory"))?;
    let db_path = exe_dir.join("database.db");

    // Defines the database URL
    let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

    // Connect to the database
    let db = Database::connect(&db_url).await?;

    // SQLite only: Set PRAGMA journal mode to DELETE for better compatibility and to reduce the database to a single file
    match db.get_database_backend() {
        DbBackend::Sqlite => {
            db.execute(Statement::from_string(DbBackend::Sqlite, "PRAGMA journal_mode = DELETE".to_owned())).await?;
        }
        _ => {}
    }
    Migrator::up(&db, None).await?;

    Ok(db)
}