use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "quay")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub id_port: i64,
    pub name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::port::Entity",
        from = "Column::IdPort",
        to = "super::port::Column::Id"
    )]
    Port,
}

impl Related<super::port::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Port.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub id_port: i64,
    pub name: String,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            id_port: model.id_port,
            name: model.name,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub id_port: i64,
    pub name: String,
}
