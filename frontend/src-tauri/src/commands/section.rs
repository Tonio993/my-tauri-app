use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::section;

#[tauri::command]
pub async fn get_sections(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::section::Dto>, String> {
    let models = section::Entity::find()
        .order_by_desc(section::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn create_section(
    section: crate::models::section::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::section::Dto, String> {
    // Validate and convert enum type
    let section_type = section.validate_type()?;
    
    let active_model = section::ActiveModel {
        id: NotSet,
        id_invoice: Set(section.id_invoice),
        r#type: Set(section_type),
        discount: Set(section.discount),
    };
    
    let model = section::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_section(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    section::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
