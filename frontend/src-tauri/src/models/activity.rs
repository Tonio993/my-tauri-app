use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "activity")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub name: String,
    pub performance_factor: f64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub name: String,
    pub performance_factor: f64,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            name: model.name,
            performance_factor: model.performance_factor,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub name: String,
    pub performance_factor: f64,
}
