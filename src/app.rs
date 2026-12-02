use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::proxies::TrustedProxies;
use crate::config::smtp::Smtp;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::mail::SmtpTransport;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            config.mail.add_mailer("smtp", MailerConfig::custom("smtp"));
        })
        .with_services(|app| {
            app.mail().extend("smtp", async |app, _mailer| {
                Ok(SmtpTransport::new(app.config().section::<Smtp>()))
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");

            if config.app.env.as_str() == "e2e" {
                routing.web(routes::e2e::routes);
            }
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<TrustedProxies>().addresses;
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}
