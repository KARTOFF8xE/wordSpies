use actix::{StreamHandler, Actor};
use actix_web::{web, App, Error, HttpRequest, HttpResponse, HttpServer, get};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
enum Requests {
    Ping,
    Hello { name: String }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
enum Responses {
    ServerNotice { text: String }
}

struct MyWs;

impl Actor for MyWs {
    type Context = ws::WebsocketContext<Self>;
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for MyWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        if let Ok(ws::Message::Text(text)) = msg && let Ok(message) = serde_json::from_str::<Requests>(&text) {
                log::info!("ws received {:?}", message);

                match message {
                    Requests::Ping => {
                        ctx.text(
                            serde_json::to_string(&Responses::ServerNotice {
                                text: "Pong".into(),
                            })
                            .unwrap(),
                        );
                    }
                    Requests::Hello { name } => {
                        let greet: String = "Hello ".to_string() + &name;
                        ctx.text(
                            serde_json::to_string(&Responses::ServerNotice {
                                text: greet,
                            })
                            .unwrap(),
                        );
                    }
                }
            }

    }
}


#[get("/ws")]
async fn websocket(req: HttpRequest, stream: web::Payload) -> Result<HttpResponse, Error> {
    ws::start(MyWs, &req, stream)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(websocket))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
