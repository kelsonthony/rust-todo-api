use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use uuid::Uuid;
use crate::application::task_service::TaskService;

#[derive(Deserialize)]
pub struct TaskInput {
    title: String,
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/tasks", web::post().to(create_task))
        .route("/tasks", web::get().to(list_tasks))
        .route("/tasks/{id}", web::get().to(get_by_id))
        .route("/tasks/{id}", web::put().to(mark_done))
        .route("/tasks/{id}", web::delete().to(delete_task))
        .route("/tasks/open", web::get().to(list_open_tasks));
}

async fn list_open_tasks(service: web::Data<TaskService>) -> impl Responder {
    let tasks = service.list_open_tasks();
    HttpResponse::Ok().json(tasks)
}

async fn create_task(service: web::Data<TaskService>, item: web::Json<TaskInput>) -> impl Responder {
    let task = service.create_task(item.title.clone());
    HttpResponse::Created().json(task)
}

async fn list_tasks(service: web::Data<TaskService>) -> impl Responder {
    HttpResponse::Ok().json(service.list_tasks())
}

async fn get_by_id(service: web::Data<TaskService>, path: web::Path<Uuid>) -> impl Responder {
    match service.get_by_id(path.into_inner()) {
        Some(task) => HttpResponse::Ok().json(task),
        None => HttpResponse::NotFound().finish(),
    }
}

async fn mark_done(service: web::Data<TaskService>, path: web::Path<Uuid>) -> impl Responder {
    match service.mark_done(path.into_inner()) {
        Some(task) => HttpResponse::Ok().json(task),
        None => HttpResponse::NotFound().finish(),
    }
}

async fn delete_task(service: web::Data<TaskService>, path: web::Path<Uuid>) -> impl Responder {
    if service.delete_task(path.into_inner()) {
        HttpResponse::NoContent().finish()
    } else {
        HttpResponse::NotFound().finish()
    }
}
