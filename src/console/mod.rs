mod inspire;
mod send_digest;

use laravel::schedule::{self, Schedule};

use crate::jobs::SendUnreadDigests;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.job(SendUnreadDigests).daily_at("08:00").on_one_runner();
    schedule
        .command("workflow:recover")
        .every_five_minutes()
        .on_one_runner();
    schedule.command("workflow:prune").daily().on_one_runner();
}
