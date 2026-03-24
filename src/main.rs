use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use sqlx::postgres::{PgPool, PgPoolOptions};
use dotenv::dotenv;
use std::env;

#[derive(Serialize, Deserialize)]
struct Task {
    id: i32,
    title: String,
    completed: bool,
}

async fn get_tasks(pool: web::Data<PgPool>) -> impl Responder {
    let tasks = sqlx::query_as!(Task, "SELECT id, title, completed FROM tasks")
        .fetch_all(pool.get_ref())
        .await;
    
    match tasks {
        Ok(tasks) => HttpResponse::Ok().json(tasks),
        Err(_) => HttpResponse::InternalServerError().finish()
    }
}

async fn create_task(task: web::Json<Task>, pool: web::Data<PgPool>) -> impl Responder {
    let result = sqlx::query!(
        "INSERT INTO tasks (title, completed) VALUES ($1, $2) RETURNING id",
        task.title, task.completed
    )
    .fetch_one(pool.get_ref())
    .await;
    
    match result {
        Ok(record) => HttpResponse::Ok().json(record.id),
        Err(_) => HttpResponse::InternalServerError().finish()
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");
    
    // Create table if not exists
    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS tasks (
            id SERIAL PRIMARY KEY,
            title VARCHAR(255) NOT NULL,
            completed BOOLEAN NOT NULL DEFAULT FALSE
        )"
    )
    .execute(&pool)
    .await
    .expect("Failed to create table");
    
    println!("Server running at http://localhost:8080");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/tasks", web::get().to(get_tasks))
            .route("/tasks", web::post().to(create_task))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}