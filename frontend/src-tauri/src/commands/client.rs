use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::client;

#[tauri::command]
pub async fn get_clients(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::client::Dto>, String> {
    let models = client::Entity::find()
        .order_by_desc(client::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_client_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::client::Dto>, String> {
    let model = client::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_client(
    client: crate::models::client::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::client::Dto, String> {
    let active_model = client::ActiveModel {
        id: NotSet,
        name: Set(client.name),
        address: Set(client.address),
        city: Set(client.city),
        vat: Set(client.vat),
        unique_code: Set(client.unique_code),
    };
    
    let model = client::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_client(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    client::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
