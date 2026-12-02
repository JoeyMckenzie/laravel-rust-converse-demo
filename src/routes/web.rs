use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    attachments, dashboard, email_verification, new_passwords, password_reset_links, registrations, sessions,
    verification_links, welcome, workspaces,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("registrations"));

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));

        route.get("/reset-password/{token}", new_passwords::create);
        route
            .post("/reset-password", new_passwords::store)
            .middleware(Throttle::per_minute(6).bucket("new-passwords"));
    });

    route.middleware(Authenticate).group(|route| {
        route.delete("/logout", sessions::destroy);

        route.get("/verify-email", email_verification::show);
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification_links::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/dashboard", dashboard::show);

            resource!(workspaces::{create, store, show});
            resource!(workspaces::channels::{store, show}).scope_bindings();
            resource!(workspaces::channels::messages::{store, update, destroy}).scope_bindings();
            resource!(workspaces::channels::messages::reactions::{store, destroy}).scope_bindings();
            resource!(workspaces::members::{index, store});
            resource!(workspaces::search::{index});

            resource!(attachments::{show});
            resource!(attachments::thumbnail::{show}).single();
        });
    });

    route.fallback(async || laravel::abort(404));
}
