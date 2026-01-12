use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::item;

#[tauri::command]
pub async fn get_items(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::item::Dto>, String> {
    let models = item::Entity::find()
        .order_by_desc(item::Column::CreatedAt)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn create_item(
    item: crate::models::item::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::item::Dto, String> {
    let active_model = item::ActiveModel {
        id: NotSet,
        name: Set(item.name),
        description: Set(item.description),
        created_at: NotSet,
    };
    
    let model = item::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_item(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    item::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
