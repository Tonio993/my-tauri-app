use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet};
use tauri::State;

use crate::models::invoice;

#[tauri::command]
pub async fn get_invoices(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::invoice::Dto>, String> {
    let models = invoice::Entity::find()
        .order_by_desc(invoice::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(|m| m.into()).collect())
}

#[tauri::command]
pub async fn create_invoice(
    invoice: crate::models::invoice::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::invoice::Dto, String> {
    let active_model = invoice::ActiveModel {
        id: NotSet,
        date: Set(invoice.date),
        id_ship: Set(invoice.id_ship),
        id_client: Set(invoice.id_client),
        id_company: Set(invoice.id_company),
        id_port: Set(invoice.id_port),
        id_quay: Set(invoice.id_quay),
    };
    
    let model = invoice::Entity::insert(active_model)
        .exec_with_returning(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(model.into())
}

#[tauri::command]
pub async fn delete_invoice(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<(), String> {
    invoice::Entity::delete_by_id(id)
        .exec(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}
