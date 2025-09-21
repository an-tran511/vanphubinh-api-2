use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Unit::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Unit::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Unit::Name).string().not_null().unique_key())
                    .col(ColumnDef::new(Unit::Symbol).string().null().unique_key())
                    .col(ColumnDef::new(Unit::FactorToBase).decimal().not_null())
                    .col(
                        ColumnDef::new(Unit::Rounding)
                            .decimal()
                            .not_null()
                            .default("1.0"),
                    )
                    .col(ColumnDef::new(Unit::ParentUnitId).uuid().null())
                    .col(
                        ColumnDef::new(Unit::Active)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_unit_parent")
                            .from(Unit::Table, Unit::ParentUnitId)
                            .to(Unit::Table, Unit::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Unit::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
enum Unit {
    #[iden = "units"]
    Table,
    Id,
    Name,
    Symbol,
    FactorToBase,
    Rounding,
    ParentUnitId,
    Active,
}
