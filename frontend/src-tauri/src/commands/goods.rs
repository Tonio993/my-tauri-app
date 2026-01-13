use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::goods;

#[tauri::command]
pub async fn get_goods(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::goods::Dto>, String> {
    let models = goods::Entity::find()
        .order_by_desc(goods::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn get_goods_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::goods::Dto>, String> {
    let model = goods::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(model.map(|m| m.into()))
}

#[tauri::command]
pub async fn create_goods(
    goods: crate::models::goods::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::goods::Dto, String> {
    let active_model = goods::ActiveModel {
        id: NotSet,
        name: Set(goods.name),
    };
    
    let model = goods::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_goods(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    goods::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
