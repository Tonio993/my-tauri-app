use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {

        manager
        .create_table(
            Table::create()
                .table(Item::Table)
                .if_not_exists()
                .col(ColumnDef::new(Item::Id).integer().not_null().auto_increment().primary_key())
                .col(ColumnDef::new(Item::Name).string().not_null())
                .col(ColumnDef::new(Item::Description).string())
                .col(ColumnDef::new(Item::CreatedAt).date_time().default(Expr::current_timestamp()))
                .to_owned(),
        )
        .await?;

        manager
            .create_table(
                Table::create()
                    .table(Port::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Port::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Port::Name).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Quay::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Quay::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Quay::IdPort).integer().not_null())
                    .col(ColumnDef::new(Quay::Name).string().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_quay_port")
                            .from(Quay::Table, Quay::IdPort)
                            .to(Port::Table, Port::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Goods::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Goods::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Goods::Name).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Activity::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Activity::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Activity::Name).string().not_null())
                    .col(ColumnDef::new(Activity::PerformanceFactor).double().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Ship::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Ship::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Ship::Name).string().not_null())
                    .col(ColumnDef::new(Ship::Nationality).string().not_null())
                    .col(ColumnDef::new(Ship::Size).integer().not_null())
                    .col(ColumnDef::new(Ship::Type).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Company::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Company::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Company::Name).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Client::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Client::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Client::Name).string().not_null())
                    .col(ColumnDef::new(Client::Address).string().not_null())
                    .col(ColumnDef::new(Client::City).string().not_null())
                    .col(ColumnDef::new(Client::Vat).string().not_null())
                    .col(ColumnDef::new(Client::UniqueCode).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Invoice::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Invoice::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Invoice::Date).string().not_null())
                    .col(ColumnDef::new(Invoice::IdShip).integer().not_null())
                    .col(ColumnDef::new(Invoice::IdClient).integer().not_null())
                    .col(ColumnDef::new(Invoice::IdCompany).integer().not_null())
                    .col(ColumnDef::new(Invoice::IdPort).integer().not_null())
                    .col(ColumnDef::new(Invoice::IdQuay).integer())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_invoice_ship")
                            .from(Invoice::Table, Invoice::IdShip)
                            .to(Ship::Table, Ship::Id),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_invoice_client")
                            .from(Invoice::Table, Invoice::IdClient)
                            .to(Client::Table, Client::Id),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_invoice_company")
                            .from(Invoice::Table, Invoice::IdCompany)
                            .to(Company::Table, Company::Id),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_invoice_port")
                            .from(Invoice::Table, Invoice::IdPort)
                            .to(Port::Table, Port::Id),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_invoice_quay")
                            .from(Invoice::Table, Invoice::IdQuay)
                            .to(Quay::Table, Quay::Id),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Section::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Section::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Section::IdInvoice).integer().not_null())
                    .col(ColumnDef::new(Section::Type).string().not_null())
                    .col(ColumnDef::new(Section::Discount).double().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_section_invoice")
                            .from(Section::Table, Section::IdInvoice)
                            .to(Invoice::Table, Invoice::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Performance::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Performance::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Performance::IdSection).integer().not_null())
                    .col(ColumnDef::new(Performance::IdActivity).integer())
                    .col(ColumnDef::new(Performance::Missing).boolean().not_null())
                    .col(ColumnDef::new(Performance::Title).string().not_null())
                    .col(ColumnDef::new(Performance::Price).double().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_performance_section")
                            .from(Performance::Table, Performance::IdSection)
                            .to(Section::Table, Section::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_performance_activity")
                            .from(Performance::Table, Performance::IdActivity)
                            .to(Activity::Table, Activity::Id),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Transport::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Transport::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Transport::IdSection).integer().not_null())
                    .col(ColumnDef::new(Transport::IdGoods).integer().not_null())
                    .col(ColumnDef::new(Transport::Type).string().not_null())
                    .col(ColumnDef::new(Transport::Amount).double().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_transport_section")
                            .from(Transport::Table, Transport::IdSection)
                            .to(Section::Table, Section::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_transport_goods")
                            .from(Transport::Table, Transport::IdGoods)
                            .to(Goods::Table, Goods::Id),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_invoice_date")
                    .table(Invoice::Table)
                    .col(Invoice::Date)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_invoice_client")
                    .table(Invoice::Table)
                    .col(Invoice::IdClient)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_section_invoice")
                    .table(Section::Table)
                    .col(Section::IdInvoice)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Elimina tabelle in ordine inverso (per foreign keys)
        manager
            .drop_table(Table::drop().table(Transport::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Performance::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Section::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Invoice::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Client::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Company::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Ship::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Activity::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Goods::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Quay::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Port::Table).to_owned())
            .await?;

        Ok(())
    }
}

// Enum per i nomi delle tabelle e colonne
#[derive(DeriveIden)]
enum Item {
    Table,
    Id,
    Name,
    Description,
    CreatedAt,
}


#[derive(DeriveIden)]
enum Port {
    Table,
    Id,
    Name,
}

#[derive(DeriveIden)]
enum Quay {
    Table,
    Id,
    IdPort,
    Name,
}

#[derive(DeriveIden)]
enum Goods {
    Table,
    Id,
    Name,
}

#[derive(DeriveIden)]
enum Activity {
    Table,
    Id,
    Name,
    PerformanceFactor,
}

#[derive(DeriveIden)]
enum Ship {
    Table,
    Id,
    Name,
    Nationality,
    Size,
    Type,
}

#[derive(DeriveIden)]
enum Company {
    Table,
    Id,
    Name,
}

#[derive(DeriveIden)]
enum Client {
    Table,
    Id,
    Name,
    Address,
    City,
    Vat,
    UniqueCode,
}

#[derive(DeriveIden)]
enum Invoice {
    Table,
    Id,
    Date,
    IdShip,
    IdClient,
    IdCompany,
    IdPort,
    IdQuay,
}

#[derive(DeriveIden)]
enum Section {
    Table,
    Id,
    IdInvoice,
    Type,
    Discount,
}

#[derive(DeriveIden)]
enum Performance {
    Table,
    Id,
    IdSection,
    IdActivity,
    Missing,
    Title,
    Price,
}

#[derive(DeriveIden)]
enum Transport {
    Table,
    Id,
    IdSection,
    IdGoods,
    Type,
    Amount,
}