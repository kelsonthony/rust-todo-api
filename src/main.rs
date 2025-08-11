use actix_web::{App, HttpServer, web};
use std::sync::Arc;
use std::env;
use dotenvy::dotenv;
use log::info;

mod domain;
mod application;
mod infrastructure;
mod api;

use application::task_service::TaskService;
use infrastructure::task_repository_in_memory::InMemoryTaskRepository;
use api::task_controller;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    //  Inicializa dotenv (.env) e logger
    dotenv().ok();
    unsafe {
        std::env::set_var("RUST_LOG", "info");
    }

    env_logger::init();
    info!("Servidor iniciado"); 

    // 🛠️ Recupera variáveis de ambiente
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("{}:{}", host, port);

    info!("Iniciando servidor na porta http://{}", addr);

    // 🔁 Injeção de dependências
    let repo = Arc::new(InMemoryTaskRepository::new());
    let service = web::Data::new(TaskService {
        repository: repo.clone(),
    });

    // 🚀 Inicia servidor Actix
    HttpServer::new(move || {
        App::new()
            .app_data(service.clone())
            .configure(task_controller::config)
    })
    .bind(addr)?
    .run()
    .await
}
