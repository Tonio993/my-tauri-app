use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TransportType {
    #[sea_orm(string_value = "LOAD")]
    Load,
    #[sea_orm(string_value = "UNLOAD")]
    Unload,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "transport")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub id_section: i64,
    pub id_goods: i64,
    pub r#type: TransportType,
    pub amount: f64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::section::Entity",
        from = "Column::IdSection",
        to = "super::section::Column::Id"
    )]
    Section,
    
    #[sea_orm(
        belongs_to = "super::goods::Entity",
        from = "Column::IdGoods",
        to = "super::goods::Column::Id"
    )]
    Goods,
}

impl Related<super::section::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Section.def()
    }
}

impl Related<super::goods::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Goods.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub id_section: i64,
    pub id_goods: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub amount: f64,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            id_section: model.id_section,
            id_goods: model.id_goods,
            r#type: String::from(model.r#type),
            amount: model.amount,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub id_section: i64,
    pub id_goods: i64,
    #[serde(rename = "type")]
    pub r#type: String,
    pub amount: f64,
}

impl NewDto {
    pub fn validate_type(&self) -> Result<TransportType, String> {
        TransportType::try_from(self.r#type.as_str())
            .map_err(|_| format!("Invalid transport type: {}. Must be one of: LOAD, UNLOAD", self.r#type))
    }
}

impl TryFrom<&str> for TransportType {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "LOAD" => Ok(TransportType::Load),
            "UNLOAD" => Ok(TransportType::Unload),
            _ => Err(format!("Invalid transport type: {}", value)),
        }
    }
}

impl From<TransportType> for String {
    fn from(value: TransportType) -> Self {
        match value {
            TransportType::Load => "LOAD".to_string(),
            TransportType::Unload => "UNLOAD".to_string(),
        }
    }
}
