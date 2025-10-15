
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tower_http::services::ServeFile;

use poise::serenity_prelude as serenity;
use serenity::all::{ChannelId, Http};
use serenity::builder::CreateMessage;
use std::{net::SocketAddr, sync::Arc};

struct Data;
type Error = Box<dyn std::error::Error + Send + Sync>;
type Ctx<'a> = poise::Context<'a, Data, Error>;

const GUILD_ID: serenity::GuildId = serenity::GuildId::new(); // <-- your guild ID here

#[poise::command(slash_command)]
async fn ping(ctx: Ctx<'_>) -> Result<(), Error> {
    ctx.say("Pong!").await?;
    Ok(())
}

#[derive(Clone)]
struct AppState {
    content: String
}

#[derive(Deserialize)]
struct MessageContent {
    username: String,
    content: String,
    timestamp: String
}

#[derive(Clone)]
struct CtxState {
    http: Arc<Http>,
    channel_id: ChannelId
}

async fn handler(State(state): State<AppState>) {
    println!("The content is: {}", state.content);
}
async fn ctx_handler(
    State(state): State<CtxState>,
    Json(payload): Json<MessageContent>
) -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    
    let message = CreateMessage::default().content(&format!("`[{}]` `{}`: {}", payload.timestamp, payload.username, payload.content));

    state.channel_id.send_message(&state.http, message)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to send message"))?;

    Ok("Message sent successfully")
}

#[poise::command(slash_command)]
async fn host_simple_server(
    ctx: Ctx<'_>,
    #[description = "Host port"] port: u16,
) -> Result<(), Error> {

    let app_state = AppState {
        content: String::from("sample_string")
    };
    let ctx_state = CtxState {
        http: ctx.serenity_context().http.clone(),
        channel_id: ctx.channel_id()
    };

    let ctx_route: Router = Router::new()
        .route("/", post(ctx_handler))
        .with_state(ctx_state);

    let app_route: Router = Router::new()
        .route("/", get(handler))
        .with_state(app_state);

    let app: Router = Router::new()
        .nest("/ctx", ctx_route)
        .nest("/app", app_route)
        .route_service("/", ServeFile::new("webserve/index.html"));

    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;

    ctx.say(&format!("Server running at http://{}", addr)).await?;
    println!("Server running at http://{}", addr);

    let serve = axum::serve(listener, app).await.unwrap();
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> { 
    let token = ""; // <-- Bot token here

    let intents = serenity::GatewayIntents::non_privileged();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![ping(), host_simple_server()],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_in_guild(
                    ctx,
                    &framework.options().commands,
                    GUILD_ID,
                )
                .await?;
                Ok(Data)
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await?;

    client.start().await?;
    Ok(())
}

