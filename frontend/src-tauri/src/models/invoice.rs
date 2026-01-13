use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "invoice")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub date: String,
    pub id_ship: i64,
    pub id_client: i64,
    pub id_company: i64,
    pub id_port: i64,
    pub id_quay: Option<i64>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::ship::Entity",
        from = "Column::IdShip",
        to = "super::ship::Column::Id"
    )]
    Ship,
    
    #[sea_orm(
        belongs_to = "super::client::Entity",
        from = "Column::IdClient",
        to = "super::client::Column::Id"
    )]
    Client,
    
    #[sea_orm(
        belongs_to = "super::company::Entity",
        from = "Column::IdCompany",
        to = "super::company::Column::Id"
    )]
    Company,
    
    #[sea_orm(
        belongs_to = "super::port::Entity",
        from = "Column::IdPort",
        to = "super::port::Column::Id"
    )]
    Port,
    
    #[sea_orm(
        belongs_to = "super::quay::Entity",
        from = "Column::IdQuay",
        to = "super::quay::Column::Id"
    )]
    Quay,
    
    #[sea_orm(has_many = "super::section::Entity")]
    Section,
}

impl Related<super::ship::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Ship.def()
    }
}

impl Related<super::client::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Client.def()
    }
}

impl Related<super::company::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Company.def()
    }
}

impl Related<super::port::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Port.def()
    }
}

impl Related<super::quay::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Quay.def()
    }
}

impl Related<super::section::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Section.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

// Nested DTOs for invoice structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceDto {
    pub id: i64,
    pub id_activity: Option<i64>,
    pub missing: bool,
    pub title: String,
    pub price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionDto {
    pub id: i64,
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
    pub performances: Vec<PerformanceDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub date: String,
    pub id_ship: i64,
    pub id_client: i64,
    pub id_company: i64,
    pub id_port: i64,
    pub id_quay: Option<i64>,
    pub sections: Vec<SectionDto>,
}

// New DTOs for creation
#[derive(Debug, Clone, Deserialize)]
pub struct NewPerformanceDto {
    pub id_activity: Option<i64>,
    pub missing: bool,
    pub title: String,
    pub price: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewSectionDto {
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
    pub performances: Vec<NewPerformanceDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub date: String,
    pub id_ship: i64,
    pub id_client: i64,
    pub id_company: i64,
    pub id_port: i64,
    pub id_quay: Option<i64>,
    pub sections: Vec<NewSectionDto>,
}
