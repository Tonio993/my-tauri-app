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
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub date: String,
    pub id_ship: i64,
    pub id_client: i64,
    pub id_company: i64,
    pub id_port: i64,
    pub id_quay: Option<i64>,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            date: model.date,
            id_ship: model.id_ship,
            id_client: model.id_client,
            id_company: model.id_company,
            id_port: model.id_port,
            id_quay: model.id_quay,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub date: String,
    pub id_ship: i64,
    pub id_client: i64,
    pub id_company: i64,
    pub id_port: i64,
    pub id_quay: Option<i64>,
}
