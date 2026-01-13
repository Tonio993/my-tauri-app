use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::transport;

#[tauri::command]
pub async fn get_transports(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::transport::Dto>, String> {
    let models = transport::Entity::find()
        .order_by_desc(transport::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_transport_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::transport::Dto>, String> {
    let model = transport::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_transport(
    transport: crate::models::transport::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::transport::Dto, String> {
    // Validate and convert enum type
    let transport_type = transport.validate_type()?;
    
    let active_model = transport::ActiveModel {
        id: NotSet,
        id_section: Set(transport.id_section),
        id_goods: Set(transport.id_goods),
        r#type: Set(transport_type),
        amount: Set(transport.amount),
    };
    
    let model = transport::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_transport(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    transport::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
