use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::activity;

#[tauri::command]
pub async fn get_activities(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::activity::Dto>, String> {
    let models = activity::Entity::find()
        .order_by_desc(activity::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_activity_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::activity::Dto>, String> {
    let model = activity::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_activity(
    activity: crate::models::activity::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::activity::Dto, String> {
    let active_model = activity::ActiveModel {
        id: NotSet,
        name: Set(activity.name),
        performance_factor: Set(activity.performance_factor),
    };
    
    let model = activity::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_activity(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    activity::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
