use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("mention_emails").default(true);
            table.boolean("digest_emails").default(true);
        })
        .await
}
