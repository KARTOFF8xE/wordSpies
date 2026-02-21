// use actix::Message;
// use actix::{Actor, StreamHandler, Addr};
// use actix_web::{HttpRequest, HttpResponse, get, web, Error};
// use actix_web_actors::ws;
// use actix_web_actors::ws::ProtocolError;
// use serde::{Serialize, Deserialize};
// use actix::prelude::*;

// #[derive(Debug)]
// struct Game{
//     id: usize,
//     // player_actor_addresses: Vec<actix::Addr<PlayerActor>>,
//     // gamemaster_actor_addresses: Vec<actix::Addr<PlayerActor>>,
// }

// // Server - Actor
// #[derive(Debug)]
// pub struct ServerActor {
//     pub games: Vec<Game>
// }

// #[derive(Debug, Message)]
// #[rtype(result = "Result<bool, std::io::Error>")]
// struct RegisterPlayer {
//     name: String
// }

// /// Server Actor implementations
// impl Actor for ServerActor {
//     type Context = actix::Context<Self>;

//     fn started(&mut self, ctx: &mut Self::Context) {
//         println!("started ServerActor with address: {:?}", ctx.address());
//     }

//     fn stopped(&mut self, ctx: &mut Self::Context) {
//         println!("stopped ServerActor with address: {:?}", ctx.address());
//     }
// }

// impl Handler<RegisterPlayer> for ServerActor {
//     type Result = Result<bool, std::io::Error>;

//     fn handle(&mut self, player: RegisterPlayer, _ctx: &mut Self::Context) -> Self::Result {
//         println!("registering player with name {:?}", player.name);

//         Ok(true)
//     }

// }

// // Player - Actor
// #[derive(Debug)]
// struct PlayerActor;

// // impl Actor for PlayerActor {
// //     type Context = ws::WebsocketContext<Self>;

// // }

// // GameMaster - Actor
// #[derive(Debug)]
// struct GameMasterActor;

// impl Actor for GameMasterActor {
//     type Context = ws::WebsocketContext<Self>;
// }

// // impl StreamHandler<Result<Message, ProtocolError>> for GameMasterActor {
// //     fn handle(&mut self, msg: Result<Message, ProtocolError>, ctx: &mut Self::Context) {

// //     }
// // }

// // GameServer - Actor
// pub struct GameServer;

// impl Actor for GameServer {
//     type Context = actix::Context<Self>;
// }

// // #[derive(Debug)]
// // struct RegisterGamemaster {
// //     id: usize,
// //     addr: Addr<GameMasterActor>,
// // }

// // impl actix::Message for RegisterGamemaster {
// //     type Result = ();
// // }

// // impl actix::Handler<RegisterPlayer> for GameServer {
// //     type Result = ();

// //     fn handle(&mut self, msg: RegisterPlayer, _: &mut Self::Context) {
// //         println!("Registering Player: {:#?}", msg);
// //     }
// // }

// // // Endpoints
// // #[get("/ws/player")]
// // pub async fn ws_handler_player(req: HttpRequest, stream: web::Payload, server: web::Data<actix::Addr<GameServer>>) -> HttpResponse {
// //     println!("started player actor");
// //     ws::start(PlayerActor{ server: server.get_ref().clone() }, &req, stream).unwrap()
// // }

// #[get("/ws/gamemaster")]
// pub async fn ws_handler_gamemaster(req: HttpRequest, stream: web::Payload) -> Result<HttpResponse, Error>  {
//     println!("started gamemaster actor");
//     // ws::start(GameMasterActor, &req, stream).unwrap()
//     Ok(AggregatedMessage::Text(text))
// }
