use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ShipType {
    #[sea_orm(string_value = "STANDARD")]
    Standard,
    #[sea_orm(string_value = "PASSENGERS")]
    Passengers,
    #[sea_orm(string_value = "MOS")]
    Mos,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ship")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub name: String,
    pub nationality: String,
    pub size: i32,
    pub r#type: ShipType,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub name: String,
    pub nationality: String,
    pub size: i32,
    #[serde(rename = "type")]
    pub r#type: String,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            name: model.name,
            nationality: model.nationality,
            size: model.size,
            r#type: String::from(model.r#type),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub name: String,
    pub nationality: String,
    pub size: i32,
    #[serde(rename = "type")]
    pub r#type: String,
}

impl NewDto {
    pub fn validate_type(&self) -> Result<ShipType, String> {
        ShipType::try_from(self.r#type.as_str())
            .map_err(|_| format!("Invalid ship type: {}. Must be one of: STANDARD, PASSENGERS, MOS", self.r#type))
    }
}

impl TryFrom<&str> for ShipType {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "STANDARD" => Ok(ShipType::Standard),
            "PASSENGERS" => Ok(ShipType::Passengers),
            "MOS" => Ok(ShipType::Mos),
            _ => Err(format!("Invalid ship type: {}", value)),
        }
    }
}

impl From<ShipType> for String {
    fn from(value: ShipType) -> Self {
        match value {
            ShipType::Standard => "STANDARD".to_string(),
            ShipType::Passengers => "PASSENGERS".to_string(),
            ShipType::Mos => "MOS".to_string(),
        }
    }
}
