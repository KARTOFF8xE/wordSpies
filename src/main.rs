use actix_web::{App, HttpServer};

mod endpoints;
use endpoints::ws_handler_player;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("WebSocket runs on ws://localhost:8080/player");

    HttpServer::new(|| App::new().service(ws_handler_player))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
