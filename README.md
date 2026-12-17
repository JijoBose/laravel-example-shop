# Example Shop

Example Shop is a Laravel for Rust 0.4.0 app built while following a 12-week study plan, with an Inertia + React frontend and PostgreSQL.

## Prerequisites

| Tool | Version | Install |
| --- | --- | --- |
| Rust | 1.99 or later (`rust-version = "1.99"` in `Cargo.toml`) | [rustup](https://rustup.rs): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Laravel CLI | 0.5.5 or compatible | macOS and Linux: `curl -fsSL https://laravel.com/install.sh \| sh` |
| Node.js and npm | Node.js `^22.18.0 \|\| ^24.11.0 \|\| >=26.0.0` (`package.json` engines) | [nodejs.org](https://nodejs.org/en/download) |
| PostgreSQL | 17 or compatible | Package manager, for example `brew install postgresql` on macOS |
| Git | Any recent version | [git-scm.com](https://git-scm.com/downloads) |

Check the installed versions:

```sh
rustc --version
laravel --version
node --version
psql --version
```

## Setup

1. Clone the repository:

   ```sh
   git clone https://github.com/JijoBose/laravel-example-shop.git
   cd laravel-example-shop
   ```

2. Create the environment file:

   ```sh
   cp .env.example .env
   ```

3. Set the database connection in `.env`. Replace the user, password, host, and database name with local values:

   ```ini
   DB_CONNECTION=postgres
   DATABASE_URL=postgres://postgres:password@127.0.0.1/example_shop
   ```

   The database does not need to exist yet; `laravel migrate` creates it.

4. Generate the application key:

   ```sh
   laravel key:generate
   ```

5. Install frontend dependencies:

   ```sh
   npm install
   ```

6. Run migrations:

   ```sh
   laravel migrate
   ```

7. Start the development server:

   ```sh
   laravel dev
   ```

   `laravel dev` runs the Rust server, a queue worker, and the Vite dev server together, and rebuilds when files change.

## URLs and routes

Open [http://localhost:8000](http://localhost:8000).

| URL | Expected result |
| --- | --- |
| `/` | `200`, the welcome page |
| `/up` | `200`, health check |
| `/api/version` | `200`, JSON such as `{"laravel":"0.4.0"}` |
| Any other URL | `404` |

Check with curl:

```sh
curl -s -o /dev/null -w '%{http_code}\n' http://localhost:8000/
curl -s http://localhost:8000/api/version
```

List all routes:

```sh
laravel route:list
```

## Tests and checks

| Task | Command |
| --- | --- |
| Run tests | `cargo test` |
| Format Rust | `cargo fmt` (check only: `cargo fmt --check`) |
| Lint Rust | `cargo clippy --all-targets` |
| Build frontend assets | `npm run build` |
| Type-check frontend | `npm run types:check` |
| Lint and format frontend | `npm run check` (apply fixes: `npm run check:fix`) |

## Troubleshooting

| Problem | Cause | Fix |
| --- | --- | --- |
| `500` on `/` with "no application encryption key has been specified" | `APP_KEY` is empty in `.env` | Run `laravel key:generate` and restart the server |
| Database connection errors, such as password authentication failed or connection refused | Wrong `DATABASE_URL`, or PostgreSQL is not running | Check the user, password, host, and port in `DATABASE_URL`, and make sure PostgreSQL is running |
| `tree: command not found` on macOS | `tree` is not installed by default | `brew install tree` |
| `laravel: command not found` | The Laravel CLI is not installed or not on `PATH` | Install the CLI, or run app commands with `cargo run -- <command>` |

## Progress

- [x] Week 1: Install and project layout
- [ ] Week 2: Routes, handlers, and config
- [ ] Week 3: Migrations, models, and factories
- [ ] Week 4: Queries, relations, and seeding
- [ ] Week 5: Validation and forms
- [ ] Week 6: Inertia pages and error handling
- [ ] Week 7: Authentication, middleware, and policies
- [ ] Week 8: Testing and debugging
- [ ] Week 9: Queues, mail, and scheduling
- [ ] Week 10: Performance, caching, and query tuning
- [ ] Week 11: Architecture and clean code
- [ ] Week 12: Production and contributing

## License

This project is open-sourced software licensed under the [MIT license](LICENSE.md).
