use serenity::all::{Context, EventHandler, GatewayIntents, Message, Ready};
use serenity::async_trait;
use serenity::Client;
use std::env;

// Botのイベントを処理するための構造体
pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
    // 1. メッセージを受信したときに発火するイベント
    async fn message(&self, ctx: Context, msg: Message) {
        // 送信者がBot自身の場合は、無限ループを防ぐために処理を直ちに終了する
        if msg.author.bot {
            return;
        }

        // ゼロ幅スペースを送信し、透明な区切りを作る
        // let invisible_separator = "\u{200B}";
        let invisible_separator = "ーーー";


        if let Err(why) = msg.channel_id.say(&ctx.http, invisible_separator).await {
            println!("メッセージ送信エラー: {:?}", why);
        }
    }

    // 2. BotがDiscordに接続完了したときに発火するイベント（復元）
    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} として接続が完了しました！", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    // .envファイルから環境変数（トークン）を読み込む（復元）
    dotenv::dotenv().ok();
    let token = env::var("DISCORD_TOKEN").expect("トークンが見つかりません");

    // Botに必要な権限（インテント）を設定
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    // クライアントの構築と起動
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("クライアントの作成に失敗しました");

    if let Err(why) = client.start().await {
        println!("クライアントのエラー: {:?}", why);
    }
}