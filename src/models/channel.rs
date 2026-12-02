use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Workspace;

#[model]
pub struct Channel {
    pub id: i64,
    pub workspace_id: i64,
    pub name: String,
    pub topic: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workspace: BelongsTo<Workspace>,
}
