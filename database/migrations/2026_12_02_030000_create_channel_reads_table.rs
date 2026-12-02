use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("channel_reads", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("channel_id").constrained().cascade_on_delete();
            table.big_integer("last_read_message_id");
            table.timestamps();

            table.unique(["user_id", "channel_id"]);
        })
        .await
}
