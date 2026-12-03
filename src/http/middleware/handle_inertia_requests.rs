use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::adminauth;
use crate::settings;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));

        if adminauth::is_admin_path(request.path()) {
            let site_name = settings::string("site.name", &laravel::config().app.name).await;
            if let Some(admin) = adminauth::current().await {
                let payload = adminauth::build_shared_admin_payload(&admin).await;
                return Ok(props! {
                    name => site_name,
                    status,
                    admin => payload,
                });
            }

            return Ok(props! {
                name => site_name,
                status,
                admin => serde_json::Value::Null,
            });
        }

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
