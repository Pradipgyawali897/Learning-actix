use actix_web::{get, Responder, HttpResponse, App, HttpServer};

#[get("/pizzas")]
async fn get_pizzas() -> impl Responder {
    HttpResponse::Ok().body("pizzas available")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().service(get_pizzas)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
