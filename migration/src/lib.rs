pub use sea_orm_migration::prelude::*;

mod m20250921_033026_create_units_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20250921_033026_create_units_table::Migration)]
    }
}
