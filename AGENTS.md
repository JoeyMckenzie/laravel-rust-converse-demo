# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript frontend built with Astryx components and StyleX.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `e2e/` — Playwright browser tests. Their fixtures live in `src/routes/e2e.rs` and register only when `APP_ENV=e2e`.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run end-to-end tests: `npm run test:e2e` (Playwright in `e2e/`; starts the app with `APP_ENV=e2e` on port 8100 against its own `laravel_e2e` database and needs Postgres, Redis, RustFS, and Mailpit running)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Reset demo data: `cargo run -- migrate:fresh --seed` (sign in as `test@example.com` / `password`; seeders live in `database/seeders/`, one module per domain)
- Mail: the app sends over SMTP to Mailpit (`mailpit` service; open its portal to read every email). Queue the unread digest now with `cargo run -- digest:send`; the `scheduler` service sends it daily at 08:00.
- Lint Rust: `cargo clippy --all-targets -- -D warnings` (clippy::pedantic is on in `Cargo.toml`; fix findings instead of adding `allow`s)
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Return `laravel::Result` from fallible code and let `?` convert foreign errors. It plays anyhow's role (`laravel::Error::msg`, `.context()`/`.with_context()` from the prelude's `ErrorContext`) and also keeps HTTP statuses, so don't add `anyhow`. Derive `thiserror::Error` (plus `laravel::errors::Status` for a status) only for errors callers match on; never hand-implement `std::error::Error`. Add context where a low-level error wouldn't say what the app was doing, and use `laravel::report` to log a failure and carry on.
- Log with `tracing` macros and structured fields (`message.id = message.id`), not interpolated strings. Use `info` for domain events (a message posted, a workspace created), `debug` for internals (cache misses, uploads, SMTP hand-offs), and `warn` for suspicious but handled cases (failed logins). The `log_context` middleware already tags every request line, and the jobs it queues, with `user`, `workspace`, and `channel`, so don't repeat those. Read the logs with `amp orb service logs app` (or `queue`).
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Tasks

Track work in Backlog.md: tasks live in `.backlog/` with `CV-` IDs, grouped into milestones. Before starting, read `backlog://workflow/overview` from the `backlog` MCP server in `.mcp.json` (or run `backlog instructions overview`), find or create the task, and keep its status, plan, and acceptance criteria current. Edit tasks through the MCP server or the `backlog` CLI, not by hand. The `backlog` service serves the board in a portal.

## Beads (trial)

Beads (`bd`) is being trialed alongside Backlog.md. Its issues use `converse-` IDs, and each imported issue names its Backlog task ID in its description.

- Run `bd prime` at the start of a session for the current workflow context.
- Find unblocked work with `bd ready` and read an issue with `bd show <id>`.
- Claim an issue with `bd update <id> --claim` before working on it, and finish it with `bd close <id>`.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
