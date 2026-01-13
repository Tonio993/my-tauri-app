use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SectionType {
    #[sea_orm(string_value = "INVOICE")]
    Invoice,
    #[sea_orm(string_value = "CREDIT")]
    Credit,
    #[sea_orm(string_value = "QUOTE")]
    Quote,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "section")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub id_invoice: i64,
    pub r#type: SectionType,
    pub discount: f64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::invoice::Entity",
        from = "Column::IdInvoice",
        to = "super::invoice::Column::Id"
    )]
    Invoice,
    
    #[sea_orm(has_many = "super::performance::Entity")]
    Performance,
}

impl Related<super::invoice::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Invoice.def()
    }
}

impl Related<super::performance::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Performance.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

// Section DTO with nested performances
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
    pub performances: Vec<crate::models::invoice::PerformanceDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
}

// Internal DTO for section creation with performances
#[derive(Debug, Clone, Deserialize)]
pub struct NewSectionWithPerformancesDto {
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
    pub performances: Vec<crate::models::invoice::NewPerformanceDto>,
}

impl NewDto {
    pub fn validate_type(&self) -> Result<SectionType, String> {
        SectionType::try_from(self.r#type.as_str())
            .map_err(|_| format!("Invalid section type: {}. Must be one of: INVOICE, CREDIT, QUOTE", self.r#type))
    }
}

impl TryFrom<&str> for SectionType {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "INVOICE" => Ok(SectionType::Invoice),
            "CREDIT" => Ok(SectionType::Credit),
            "QUOTE" => Ok(SectionType::Quote),
            _ => Err(format!("Invalid section type: {}", value)),
        }
    }
}

impl From<SectionType> for String {
    fn from(value: SectionType) -> Self {
        match value {
            SectionType::Invoice => "INVOICE".to_string(),
            SectionType::Credit => "CREDIT".to_string(),
            SectionType::Quote => "QUOTE".to_string(),
        }
    }
}
