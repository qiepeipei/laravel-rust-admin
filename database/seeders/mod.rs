mod admin;

use laravel::db::seeder;

pub use admin::admin;

/// Seed the application's database.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin().await
}
