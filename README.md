# Rust API with Actix and PostgreSQL

A simple REST API built with Rust, Actix-web, and PostgreSQL.

## Features
- Create tasks (POST /tasks)
- List all tasks (GET /tasks)

## Technologies
- Rust
- Actix-web
- Tokio
- PostgreSQL
- sqlx

## How to run

1. Install PostgreSQL and create a database:
   ```bash
   createdb rust_api_demo
   ```

2. Set up your `.env` file:
   ```
   DATABASE_URL=postgres://postgres:postgres@localhost/rust_api_demo
   ```

3. Run the server:
   ```bash
   cargo run
   ```

4. Test with curl:
   ```bash
   curl -X POST http://localhost:8080/tasks -H "Content-Type: application/json" -d '{"id":0,"title":"Learn Rust","completed":false}'
   curl http://localhost:8080/tasks
   ```

