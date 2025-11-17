mod models;
use validator::Validate;
use crate::models::BuyPizzaRequest; 

use actix_web::{get, post, patch, Responder, HttpResponse, App, HttpServer, web};

#[get("/pizzas")]
async fn get_pizzas() -> impl Responder {
    HttpResponse::Ok().body("Pizzas available")
}

#[post("/buypizza")]
async fn buy_pizza(body: web::Json<BuyPizzaRequest>) -> impl Responder {
    let pizza_request = body.into_inner();

    match pizza_request.validate() {
        Ok(_) => {
            let pizza_name = pizza_request.name.clone();
            HttpResponse::Ok().body(format!("Pizza entered is {}", pizza_name))
        }
        Err(_) => HttpResponse::BadRequest().body("Pizza name required"),
    }
}

#[patch("/updatepizza/{uid}")]
async fn update_pizza() -> impl Responder {
    HttpResponse::Ok().body("Updating pizza")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(get_pizzas)
            .service(buy_pizza)
            .service(update_pizza)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
