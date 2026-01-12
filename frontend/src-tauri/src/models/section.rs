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
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            id_invoice: model.id_invoice,
            r#type: String::from(model.r#type),
            discount: model.discount,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub id_invoice: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub discount: f64,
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
