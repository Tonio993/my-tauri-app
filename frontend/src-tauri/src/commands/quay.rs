use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::quay;

#[tauri::command]
pub async fn get_quays(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::quay::Dto>, String> {
    let models = quay::Entity::find()
        .order_by_desc(quay::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_quay_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::quay::Dto>, String> {
    let model = quay::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_quay(
    quay: crate::models::quay::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::quay::Dto, String> {
    let active_model = quay::ActiveModel {
        id: NotSet,
        id_port: Set(quay.id_port),
        name: Set(quay.name),
    };
    
    let model = quay::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_quay(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    quay::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
