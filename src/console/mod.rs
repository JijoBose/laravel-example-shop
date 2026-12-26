mod inspire;

use laravel::schedule::{self, Schedule};

use crate::models::Order;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule.call(report_pending_orders).daily_at("09:00");
}

async fn report_pending_orders() -> laravel::Result<()> {
    let pending = Order::query().filter(Order::status.eq("pending")).count().await?;

    tracing::info!(pending, "Daily pending orders report");

    Ok(())
}
