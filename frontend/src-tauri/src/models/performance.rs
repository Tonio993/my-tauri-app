use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "performance")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub id_section: i64,
    pub id_activity: Option<i64>,
    pub missing: bool,
    pub title: String,
    pub price: f64,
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
        belongs_to = "super::activity::Entity",
        from = "Column::IdActivity",
        to = "super::activity::Column::Id"
    )]
    Activity,
}

impl Related<super::section::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Section.def()
    }
}

impl Related<super::activity::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Activity.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dto {
    pub id: i64,
    pub id_section: i64,
    pub id_activity: Option<i64>,
    pub missing: bool,
    pub title: String,
    pub price: f64,
}

impl From<Model> for Dto {
    fn from(model: Model) -> Self {
        Dto {
            id: model.id,
            id_section: model.id_section,
            id_activity: model.id_activity,
            missing: model.missing,
            title: model.title,
            price: model.price,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewDto {
    pub id_section: i64,
    pub id_activity: Option<i64>,
    pub missing: bool,
    pub title: String,
    pub price: f64,
}
