# Study Notes

Personal notes from the 12-week Laravel for Rust study plan, based on this repository.

## Week 1: Install and project layout

Stack: Laravel for Rust 0.4.0, Laravel CLI 0.5.5, Inertia + React + TypeScript + Tailwind, PostgreSQL.

### Key paths

| Path | What it holds |
| --- | --- |
| `src/main.rs` | Program entry point. Sets the mimalloc allocator and calls `app::configure().run()`. |
| `src/lib.rs` | Declares the modules (`app`, `config`, `http`, `models`, `routes`, and others). The library crate is always named `app`, even though the package is `example-shop`. |
| `src/app.rs` | Application setup: registers migrations and the schema, session auth with the `User` model, routing (web, API, channels, and the `/up` health check), and web middleware (Inertia middleware and the example middleware). |
| `src/routes/` | Route definitions. `web.rs` maps `GET /` to `welcome::show` and has a fallback that returns 404. `api.rs` maps `GET /version` to a JSON response, served under `/api`. `channels.rs` holds broadcast channels. |
| `src/http/handlers/` | Request handlers. `welcome.rs` renders the Inertia page `Welcome` with the framework version as a prop. `mod.rs` declares the handler modules. |
| `src/config/` | Configuration sections: `database.rs` (connections, read from `DB_CONNECTION` and `DATABASE_URL`), `cors.rs`, and `services.rs` (custom sections such as `Sentry`, read from `SENTRY_DSN`). |
| `database/migrations/` | Migrations, written in Rust and run in filename order. |
| `database/seeders/` | Seeders run by `laravel db:seed`. |
| `resources/js/pages/` | Inertia React page components: `Welcome.tsx` and `Error.tsx`. |
| `resources/views/` | `app.html`, the root HTML view that loads the frontend. |
| `tests/` | Feature tests: `welcome.rs` checks that `/` returns OK, and `api.rs` checks the JSON from `/api/version`. |
| `.env` | Local settings and secrets. Not committed (listed in `.gitignore`). |
| `.env.example` | Template of default settings without secrets. A fresh clone copies it to `.env`. |
| `Cargo.toml` | Package `example-shop`, edition 2024, `rust-version = "1.99"`, `laravel-rust` 0.4 with the `database-postgres`, `redis`, and `sqs` features. |
| `AGENTS.md` | Project layout, commands, and conventions. |

### Starter migrations

| Migration | Creates |
| --- | --- |
| `0001_01_01_000000_create_users_table` | `users`: id, name, unique email, email_verified_at, password, remember token, timestamps. |
| `0001_01_01_000001_create_sessions_table` | `sessions` (`laravel::session::table!()`): session id, user_id, ip_address, user_agent, payload, last_activity. |
| `0001_01_01_000002_create_cache_table` | `cache` and `cache_locks` (`laravel::cache::tables!()`). |
| `0001_01_01_000003_create_jobs_table` | `jobs`, `failed_jobs`, and the job batch tables (`laravel::queue::tables!()`). |

After `laravel migrate`, the database also has a `migrations` table that records which migrations ran.

### Commands learned

| Command | Purpose |
| --- | --- |
| `laravel new example-shop --rust` | Create a Laravel for Rust app |
| `cp .env.example .env` | Create the local environment file |
| `laravel key:generate` | Set `APP_KEY`; without it, pages return 500 |
| `laravel migrate` | Create the database if needed and run pending migrations |
| `laravel migrate:status` | Show which migrations ran |
| `laravel list` | List app commands |
| `laravel route:list` | List routes |
| `laravel dev` | Run the server, queue worker, and Vite together |
| `laravel serve` | Run only the server |
| `cargo test` | Run tests |
| `cargo fmt` / `cargo clippy --all-targets` | Format and lint Rust |
| `npm run build` / `npm run types:check` | Build and type-check the frontend |
| `tree -L 2 -I 'target|node_modules'` | Show the project layout |

### Things to remember

- There is no tinker or REPL, and no model or controller generators, in the current CLI.
- Migrations are forward-only.
- `laravel new` generates `APP_KEY`, but a fresh clone needs `laravel key:generate`.

## Week 2 onward

