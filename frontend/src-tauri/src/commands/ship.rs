use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::ship;

#[tauri::command]
pub async fn get_ships(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::ship::Dto>, String> {
    let models = ship::Entity::find()
        .order_by_desc(ship::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_ship_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::ship::Dto>, String> {
    let model = ship::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_ship(
    ship: crate::models::ship::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::ship::Dto, String> {
    // Validate and convert enum type
    let ship_type = ship.validate_type()?;
    
    let active_model = ship::ActiveModel {
        id: NotSet,
        name: Set(ship.name),
        nationality: Set(ship.nationality),
        size: Set(ship.size),
        r#type: Set(ship_type),
    };
    
    let model = ship::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_ship(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    ship::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
