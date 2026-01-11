use sqlx::{sqlite::SqlitePool, migrate::MigrateDatabase, Sqlite};
use std::env;

/**
 * Initialize the SQLite database and run migrations.
 */
pub async fn init_database() -> Result<SqlitePool, Box<dyn std::error::Error>> {
    
    // Determine the path for the SQLite database file
    let exe_path = env::current_exe()?;
    let exe_dir = exe_path.parent()
        .ok_or("Failed to get executable directory")?;
    let db_path = exe_dir.join("database.db");

    // Defines the database URL
    let db_url = format!("sqlite:{}?mode=rw", db_path.display());

    // Create the database file if it does not exist
    if !Sqlite::database_exists(&db_url).await.unwrap_or(false) {
        Sqlite::create_database(&db_url).await?;
    }
    
    // Create the connection pool for the SQLite database
    let pool = SqlitePool::connect(&db_url).await?;

    // Set journal mode to DELETE for better compatibility and to reduce the database to a single file
    sqlx::query("PRAGMA journal_mode = DELETE")
    .execute(&pool)
    .await?;

    // Run database migrations    
    sqlx::migrate!("db\\migrations").run(&pool).await?;
    
    Ok(pool)
}