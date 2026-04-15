# Axum Payment Gateway API

A starter REST API in Rust using Axum with:
- JWT authentication
- PostgreSQL + SQLx
- MVC-ish layering: routes -> controllers -> services -> repositories -> models
- middleware for auth, tracing, timeout, and CORS
- auto-generated OpenAPI docs with Utoipa + Swagger UI
- Docker + docker-compose

## Stack choices

- **axum 0.8.8** for routing and middleware integration. citeturn1search0
- **sqlx 0.8.6** for async PostgreSQL access. citeturn0search2
- **utoipa 5.4.0** for code-first OpenAPI generation. citeturn1search1
- **utoipa-swagger-ui 9.0.2** to serve Swagger UI for Axum. citeturn1search2turn1search5

## Run locally

```bash
cp .env.example .env
# update values if needed
cargo run
```

The app runs on `http://localhost:8080`.
Swagger UI is at `http://localhost:8080/docs`.
Health check is at `http://localhost:8080/health`.

Database config supports two modes:
- `DATABASE_URL=...`
- `APP_ENV=DEV|STG|PROD` plus matching `{ENV}_DB_HOST`, `{ENV}_DB_PORT`, `{ENV}_DB_NAME`, `{ENV}_DB_USER`, `{ENV}_DB_PASSWORD`

If `DATABASE_URL` is set, it takes precedence.

Migrations run automatically on startup.
Seeders are optional and run only when `RUN_SEEDERS=true`.
The admin seeder reads `SEED_ADMIN_PASSWORD` and hashes it before insert/update.

The repo now includes:
- `migrations/202604060001_init.sql` for base schema
- `migrations/202604150001_add_updated_at_trigger.sql` for `updated_at` triggers
- `seeders/002_sample_payments.sql`

## Run with Docker

```bash
docker compose up --build
```

## Default admin

When `RUN_SEEDERS=true`, the seeder creates or updates this admin user:
- email: `admin@example.com`
- password: value from `SEED_ADMIN_PASSWORD` (default in `.env.example` is `admin123456`)

## Project structure

```text
.
├── migrations/
├── seeders/
├── src/
│   ├── config/
│   ├── controllers/
│   ├── dtos/
│   ├── middleware/
│   ├── models/
│   ├── repositories/
│   ├── routes/
│   ├── seeders/
│   ├── services/
│   ├── utils/
│   └── main.rs
├── Cargo.toml
├── Dockerfile
├── docker-compose.yml
└── README.md
```

- `src/main.rs`: application entrypoint; loads env, connects to PostgreSQL, runs migrations/seeders, mounts routes, and serves Swagger UI.
- `src/config/`: app configuration and environment parsing.
- `src/controllers/`: HTTP handlers for auth, users, payments, and health endpoints.
- `src/dtos/`: request and response payload types used by handlers and OpenAPI docs.
- `src/middleware/`: cross-cutting request logic, currently JWT authentication and authorization helpers.
- `src/models/`: database-facing structs that map query results into Rust types.
- `src/repositories/`: SQLx data access layer for `users` and `payments`.
- `src/routes/`: Axum route registration, grouped by domain.
- `src/seeders/`: Rust-based seeder orchestration, including password hashing for seeded admin users.
- `src/services/`: business logic between controllers and repositories.
- `src/utils/`: shared helpers like API response wrappers, JWT functions, password hashing, and app errors.
- `migrations/`: schema evolution SQL files executed on startup.
- `seeders/`: SQL seed data for non-sensitive sample data such as payments.
- `Cargo.toml`: Rust package manifest and dependencies.
- `Dockerfile`: container image definition for the API service.
- `docker-compose.yml`: local multi-container setup for the app and dependencies.

## API overview

### Public
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`

### Protected
- `GET|POST /api/v1/users`
- `GET|PUT|DELETE /api/v1/users/{id}`
- `GET|POST /api/v1/payments`
- `GET|PUT|DELETE /api/v1/payments/{id}`

## Suggestions for a real payment gateway

1. Add `merchants`, `api_keys`, `webhooks`, `refunds`, and `transactions` tables.
2. Never store raw card data unless you are prepared for PCI DSS scope.
3. Add idempotency keys for payment creation.
4. Add request signing for merchant-to-gateway callbacks.
5. Add audit logs and soft delete for sensitive business entities.
6. Split roles into `admin`, `merchant_admin`, and `merchant_viewer`.
7. Add pagination, filtering, and rate limiting.
8. Add integration tests with testcontainers or a disposable PostgreSQL.

## Notes

This environment did not have Rust installed, so the project files were prepared but not compiled here.
