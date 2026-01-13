use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::port;

#[tauri::command]
pub async fn get_ports(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::port::Dto>, String> {
    let models = port::Entity::find()
        .order_by_desc(port::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_port_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::port::Dto>, String> {
    let model = port::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_port(
    port: crate::models::port::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::port::Dto, String> {
    let active_model = port::ActiveModel {
        id: NotSet,
        name: Set(port.name),
    };
    
    let model = port::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_port(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    port::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
