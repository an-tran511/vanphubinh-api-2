use sea_orm::{PartialModelTrait, entity::prelude::*};
use uuid::Uuid;

use crate::domain::_entities::unit::Entity;

#[derive(DerivePartialModel)]
#[sea_orm(entity = "crate::domain::_entities::unit::Entity")]
pub struct UnitModel {
    pub id: Uuid,
    pub name: String,
    pub symbol: String,
    pub factor_to_base: f64,
    pub rounding: f64,
}

async fn get_all_units(db: &DatabaseConnection) -> Result<Vec<UnitModel>, DbErr> {
    let units = UnitModel::select_cols(select().from(UnitModel::Entity))
        .from(UnitModel::Entity)
        .all(db)
        .await?;
    Ok(units)
}
