use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "client")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub name: String,
    pub address: String,
    pub city: String,
    pub vat: String,
    pub unique_code: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub name: String,
    pub address: String,
    pub city: String,
    pub vat: String,
    pub unique_code: String,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            name: model.name,
            address: model.address,
            city: model.city,
            vat: model.vat,
            unique_code: model.unique_code,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub name: String,
    pub address: String,
    pub city: String,
    pub vat: String,
    pub unique_code: String,
}
