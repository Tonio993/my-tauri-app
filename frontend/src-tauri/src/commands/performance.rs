use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::performance;

#[tauri::command]
pub async fn get_performances(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::performance::Dto>, String> {
    let models = performance::Entity::find()
        .order_by_desc(performance::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_performance_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::performance::Dto>, String> {
    let model = performance::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_performance(
    performance: crate::models::performance::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::performance::Dto, String> {
    let active_model = performance::ActiveModel {
        id: NotSet,
        id_section: Set(performance.id_section),
        id_activity: Set(performance.id_activity),
        missing: Set(performance.missing),
        title: Set(performance.title),
        price: Set(performance.price),
    };
    
    let model = performance::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_performance(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    performance::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
