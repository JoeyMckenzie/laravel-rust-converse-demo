use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("messages", |table| {
            table.id();
            table.foreign_id("channel_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["channel_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.foreign_id("message_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("path");
            table.string("content_type").nullable();
            table.big_integer("size");
            table.string("thumbnail_path").nullable();
            table.timestamps();
        })
        .await
}
