use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder, Set, NotSet, TransactionTrait};
use tauri::State;

use crate::models::{invoice, section, performance};

async fn build_invoice_dto(
    invoice_model: invoice::Model,
    db: &DatabaseConnection
) -> Result<crate::models::invoice::Dto, String> {
    // Load sections for this invoice using relation
    let section_models = invoice::Entity::find_by_id(invoice_model.id)
        .find_also_related(section::Entity)
        .order_by_asc(section::Column::Id)
        .all(db)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter_map(|(_, section)| section)
        .collect::<Vec<_>>();
    
    let mut sections = Vec::new();
    for section_model in section_models {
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
        
        sections.push(crate::models::invoice::SectionDto {
            id: section_model.id,
            id_invoice: section_model.id_invoice,
            r#type: String::from(section_model.r#type),
            discount: section_model.discount,
            performances,
        });
    }
    
    Ok(crate::models::invoice::Dto {
        id: invoice_model.id,
        date: invoice_model.date,
        id_ship: invoice_model.id_ship,
        id_client: invoice_model.id_client,
        id_company: invoice_model.id_company,
        id_port: invoice_model.id_port,
        id_quay: invoice_model.id_quay,
        sections,
    })
}

#[tauri::command]
pub async fn get_invoices(db: State<'_, DatabaseConnection>) -> Result<Vec<crate::models::invoice::Dto>, String> {
    let models = invoice::Entity::find()
        .order_by_desc(invoice::Column::Id)
        .all(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    let mut invoices = Vec::new();
    for model in models {
        invoices.push(build_invoice_dto(model, db.inner()).await?);
    }
    Ok(invoices)
}

#[tauri::command]
pub async fn get_invoice_by_id(
    id: i64,
    db: State<'_, DatabaseConnection>
) -> Result<Option<crate::models::invoice::Dto>, String> {
    let model = invoice::Entity::find_by_id(id)
        .one(db.inner())
        .await
        .map_err(|e| e.to_string())?;
    
    match model {
        Some(m) => Ok(Some(build_invoice_dto(m, db.inner()).await?)),
        None => Ok(None),
    }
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

#[tauri::command]
pub async fn create_invoice(
    invoice_data: crate::models::invoice::NewDto,
    db: State<'_, DatabaseConnection>
) -> Result<crate::models::invoice::Dto, String> {
    // Start a transaction
    let txn = db.inner().begin().await.map_err(|e| e.to_string())?;
    
    // Create the invoice
    let invoice_active_model = invoice::ActiveModel {
        id: NotSet,
        date: Set(invoice_data.date),
        id_ship: Set(invoice_data.id_ship),
        id_client: Set(invoice_data.id_client),
        id_company: Set(invoice_data.id_company),
        id_port: Set(invoice_data.id_port),
        id_quay: Set(invoice_data.id_quay),
    };
    
    let invoice_model = invoice::Entity::insert(invoice_active_model)
        .exec_with_returning(&txn)
        .await
        .map_err(|e| e.to_string())?;
    
    let invoice_id = invoice_model.id;
    
    // Create sections with their performances
    for section_data in invoice_data.sections {
        // Validate section type
        let section_type = section::NewDto {
            id_invoice: invoice_id,
            r#type: section_data.r#type.clone(),
            discount: section_data.discount,
        }.validate_type()?;
        
        // Create the section
        let section_active_model = section::ActiveModel {
            id: NotSet,
            id_invoice: Set(invoice_id),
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
    }
    
    // Commit the transaction (if any error occurred above, txn will be dropped and rolled back)
    txn.commit().await.map_err(|e| e.to_string())?;
    
    // Build the full DTO with nested sections and performances
    build_invoice_dto(invoice_model, db.inner()).await
}
