use actix::Actor;
use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, get, web};
use actix_web_actors::ws;

use actix::prelude::*;
mod handlers;
mod messages;
mod models;
mod wordlist;
use crate::handlers::server_actor::ServerActor;
use crate::handlers::websocket::MyWs;

#[get("/ws")]
async fn websocket(
    req: HttpRequest,
    stream: web::Payload,
    app_state: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let ws = MyWs {
        server_address: app_state.server_actor_address.clone(),
        participant_session: None,
        participant_join_pending: false,
    };

    ws::start(ws, &req, stream)
}

struct AppState {
    server_actor_address: Addr<ServerActor>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let server_actor = ServerActor {
        games: Vec::new(),
        connections: Vec::new(),
    };

    let server_address = server_actor.start();
    log::info!("started serverActor");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(AppState {
                server_actor_address: server_address.clone(),
            }))
            .service(websocket)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
