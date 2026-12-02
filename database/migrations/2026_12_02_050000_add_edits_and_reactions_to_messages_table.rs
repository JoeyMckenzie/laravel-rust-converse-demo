use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("messages", |table| {
            table.timestamp("edited_at").nullable();
        })
        .await?;

    tx.schema()
        .create("reactions", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("emoji").length(16);
            table.timestamps();

            table.unique(["message_id", "user_id", "emoji"]);
        })
        .await
}
