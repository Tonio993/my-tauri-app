use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet, TransactionTrait};
use tauri::State;

use crate::models::{section, performance};

async fn build_section_dto(
    section_model: section::Model,
    db: &DatabaseConnection
) -> Result<crate::models::section::Dto, String> {
    // Load performances for this section using relation
    let perf_models = section::Entity::find_by_id(section_model.id)
        .find_also_related(performance::Entity)
        .order_by_asc(performance::Column::Id)
        .all(db)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter_map(|(_, perf)| perf)
        .collect::<Vec<_>>();
    
    let performances: Vec<crate::models::invoice::PerformanceDto> = perf_models
        .into_iter()
        .map(|p| crate::models::invoice::PerformanceDto {
            id: p.id,
            id_activity: p.id_activity,
            missing: p.missing,
            title: p.title,
            price: p.price,
        })
        .collect();
    
    Ok(crate::models::section::Dto {
        id: section_model.id,
        id_invoice: section_model.id_invoice,
        r#type: String::from(section_model.r#type),
        discount: section_model.discount,
        performances,
    })
}

#[tauri::command]
pub async fn get_sections(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::section::Dto>, String> {
    let models = section::Entity::find()
        .order_by_desc(section::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    let mut sections = Vec::new();
    for model in models {
        sections.push(build_section_dto(model, db.inner()).await?);
    }
    Ok(sections)
}

#[tauri::command]
pub async fn get_section_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::section::Dto>, String> {
    let model = section::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    match model {
        Some(m) => Ok(Some(build_section_dto(m, db.inner()).await?)),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn create_section(
    section_data: crate::models::section::NewSectionWithPerformancesDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::section::Dto, String> {
    // Start a transaction
    let txn = db.inner().begin().await.map_err(|e| e.to_string())?;
    
    // Validate section type
    let section_type = section::NewDto {
        id_invoice: section_data.id_invoice,
        r#type: section_data.r#type.clone(),
        discount: section_data.discount,
    }.validate_type()?;
    
    // Create the section
    let section_active_model = section::ActiveModel {
        id: NotSet,
        id_invoice: Set(section_data.id_invoice),
        r#type: Set(section_type),
        discount: Set(section_data.discount),
    };
    
    let section_model = section::Entity::insert(section_active_model)
        .exec_with_returning(&txn)
        .await
        .map_err(|e| e.to_string())?;
    
    let section_id = section_model.id;
    
    // Create performances for this section
    for perf_data in section_data.performances {
        let perf_active_model = performance::ActiveModel {
            id: NotSet,
            id_section: Set(section_id),
            id_activity: Set(perf_data.id_activity),
            missing: Set(perf_data.missing),
            title: Set(perf_data.title),
            price: Set(perf_data.price),
        };
        
        performance::Entity::insert(perf_active_model)
            .exec(&txn)
            .await
            .map_err(|e| e.to_string())?;
    }
    
    // Commit the transaction
    txn.commit().await.map_err(|e| e.to_string())?;
    
    // Build the full DTO with nested performances
    build_section_dto(section_model, db.inner()).await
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
