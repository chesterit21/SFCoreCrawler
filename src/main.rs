use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use serde::Serialize;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::env;
use tera::Context;
use tera::Tera;

// Import model
mod models;
mod repositories;

use models::user::User;
use models::user::UserForm;
use repositories::user_repository::UserRepository;

// Struct untuk response API
#[derive(Serialize)]
struct StatusResponse {
    status: String,
    message: String,
}

// State Aplikasi (Data yang dishare ke semua route)
struct AppState {
    tmpl: Tera,           // Template engine
    repo: UserRepository, // Repository DB
}

// 1. Tampilkan Halaman User (READ)
#[get("/")]
async fn index(data: web::Data<AppState>) -> impl Responder {
    // Panggil fungsi find_all dari Repository
    match data.repo.find_all().await {
        Ok(users) => {
            // Masukkan data users ke template HTML
            let mut context = Context::new();
            context.insert("users", &users);

            let rendered = data.tmpl.render("index.html", &context).unwrap();
            HttpResponse::Ok().body(rendered)
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e)),
    }
}

#[get("/status")]
async fn cek_database(pool: web::Data<PgPool>) -> impl Responder {
    match sqlx::query("Select 1").execute(pool.get_ref()).await {
        Ok(_) => HttpResponse::Ok().json(StatusResponse {
            status: "success".to_string(),
            message: "Database connection successful".to_string(),
        }),
        Err(_) => HttpResponse::InternalServerError().json(StatusResponse {
            status: "error".to_string(),
            message: "Database connection failed".to_string(),
        }),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    //1. Load variable dari file .env
    dotenvy::dotenv().ok();

    //2 . Ambil Url Database
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    //3. Membuat Connection Pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create connection pool");

    // 2. Setup Repository
    let repo = UserRepository::new(pool);

    // 3. Setup Template Engine (Tera)
    // Mencari semua file html di folder templates/
    let tera = Tera::new("templates/**/*").expect("Gagal parsing templates");

    // 4. Jalankan Server
    // Kita bungkus repo dan tera ke dalam AppState agar bisa dipanggil di handler
    let app_state = web::Data::new(AppState { tmpl: tera, repo });
    println!("Server berjalan di http://127.0.0.1:8080");
    //4. Membuat Http Server
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .service(index)
            .service(cek_database)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
