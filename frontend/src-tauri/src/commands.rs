use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri::State;

/**
 * Data structure representing an item in the database.
 */
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Item {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
}

/**
 * Data structure for creating a new item.
 */
#[derive(Debug, Deserialize)]
pub struct NewItem {
    pub name: String,
    pub description: Option<String>,
}

/**
 * Fetch all items from the database.
 */
#[tauri::command]
pub async fn get_items(pool: State<'_, SqlitePool>) -> Result<Vec<Item>, String> {
    sqlx::query_as::<_, Item>("SELECT * FROM items ORDER BY created_at DESC")
        .fetch_all(pool.inner())
        .await
        .map_err(|e| e.to_string())
}

/**
 * Create a new item in the database.
 */
#[tauri::command]
pub async fn create_item(
    item: NewItem,
    pool: State<'_, SqlitePool>
) -> Result<Item, String> {
    let result = sqlx::query(
        "INSERT INTO items (name, description) VALUES (?, ?)"
    )
    .bind(&item.name)
    .bind(&item.description)
    .execute(pool.inner())
    .await
    .map_err(|e| e.to_string())?;
    
    let id = result.last_insert_rowid();
    
    sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = ?")
        .bind(id)
        .fetch_one(pool.inner())
        .await
        .map_err(|e| e.to_string())
}

/**
 * Delete an item from the database by ID.
 */
#[tauri::command]
pub async fn delete_item(
    id: i64,
    pool: State<'_, SqlitePool>
) -> Result<(), String> {
    sqlx::query("DELETE FROM items WHERE id = ?")
        .bind(id)
        .execute(pool.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}