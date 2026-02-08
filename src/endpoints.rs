use actix::{Actor, StreamHandler};
use actix_web::{HttpRequest, HttpResponse, get, web};
use actix_web_actors::ws;

mod messages;
use messages::{PlayerMessage, ServerMessage};

mod get_fields;
use get_fields::get_fields;

struct WordSpiesWebSocket {
    name: Option<String>,
}

impl Actor for WordSpiesWebSocket {
    type Context = ws::WebsocketContext<Self>;
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WordSpiesWebSocket {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        let Ok(ws::Message::Text(text)) = msg else {
            return;
        };

        let Ok(client_msg) = serde_json::from_str::<PlayerMessage>(&text) else {
            return;
        };

        match client_msg {
            PlayerMessage::Ping => {
                let reply = ServerMessage::Pong;
                ctx.text(serde_json::to_string(&reply).unwrap());
            }
            PlayerMessage::StartGame => {
                let reply = ServerMessage::StartGameResponse { words: get_fields().unwrap() };
                ctx.text(serde_json::to_string(&reply).unwrap());
            }
            PlayerMessage::LoginWord { field_index, team } => {
                let reply = ServerMessage::Pong;
                ctx.text(serde_json::to_string(&reply).unwrap());
            }
        }
    }
}

#[get("/player")]
pub async fn ws_handler_player(req: HttpRequest, stream: web::Payload) -> HttpResponse {
    ws::start(WordSpiesWebSocket { name: None }, &req, stream).unwrap()
}
