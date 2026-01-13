use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::company;

#[tauri::command]
pub async fn get_companies(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::company::Dto>, String> {
    let models = company::Entity::find()
        .order_by_desc(company::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_company_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::company::Dto>, String> {
    let model = company::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_company(
    company: crate::models::company::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::company::Dto, String> {
    let active_model = company::ActiveModel {
        id: NotSet,
        name: Set(company.name),
    };
    
    let model = company::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_company(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    company::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
