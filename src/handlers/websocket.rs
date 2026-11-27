use actix::prelude::*;
use actix::{Actor, StreamHandler};
use actix_web_actors::ws;

use crate::handlers::server_actor::ServerActor;
use crate::messages::external::{Requests, Responses};
use crate::messages::internal::{
    InitGameRequestInternal, InitGameResponseInternal, InitParticipantRequestInternal,
    InitParticipantResponseInternal,
};
pub struct MyWs {
    pub server_address: Addr<ServerActor>,
}

impl Actor for MyWs {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, _: &mut Self::Context) {
        log::info!("Registering new Actor at ServerActor",);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for MyWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        if let Ok(ws::Message::Text(text)) = msg
            && let Ok(message) = serde_json::from_str::<Requests>(&text)
        {
            log::debug!("ws received {:?}", message);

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
                        serde_json::to_string(&Responses::ServerNotice { text: greet }).unwrap(),
                    );
                }
                Requests::InitGameRequest {
                    team_count,
                    width,
                    height,
                    cards_per_team,
                    hardcore,
                } => {
                    log::info!(
                        "requesting a new game with {team_count} teams on a {width}x{height} board"
                    );
                    self.server_address.do_send(InitGameRequestInternal {
                        requesting_actor_address: ctx.address(),
                        team_count,
                        width,
                        height,
                        cards_per_team,
                        hardcore,
                    });
                }
                Requests::InitParticipantRequest { part, game_id } => {
                    log::info!(
                        "new {:?} requests participation in game with id {}",
                        part,
                        game_id
                    );
                    self.server_address.do_send(InitParticipantRequestInternal {
                        address: ctx.address(),
                        game_id,
                        part,
                    });
                }
            }
        }
    }
}

impl Handler<InitGameResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: InitGameResponseInternal, ctx: &mut Self::Context) -> Self::Result {
        match msg.game_id {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(game_id) => {
                ctx.text(serde_json::to_string(&Responses::InitGameResponse { game_id }).unwrap());
            }
        };

        Ok(true)
    }
}

impl Handler<InitParticipantResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(
        &mut self,
        msg: InitParticipantResponseInternal,
        ctx: &mut Self::Context,
    ) -> Self::Result {
        match msg.game {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(view) => {
                ctx.text(
                    serde_json::to_string(&Responses::InitParticipantResponse {
                        game_id: view.game_id,
                        part: msg.part,
                        view,
                    })
                    .unwrap(),
                );
            }
        }

        Ok(true)
    }
}
