use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;
use std::env;

// Botのイベントを処理するための構造体
struct Handler;

#[async_trait]
impl EventHandler for Handler {
    // メッセージを受信したときに発火するイベント
    async fn message(&self, ctx: Context, msg: Message) {
        // 1. 送信者がBot自身の場合は、無限ループを防ぐために処理を直ちに終了する
        if msg.author.bot {
            return;
        }

        // 2. メッセージが送信されたチャンネルに「＊＊＊」を送信する
        // .await は「送信完了まで待機する」という非同期処理の合図
        if let Err(why) = msg.channel_id.say(&ctx.http, "＊＊＊").await {
            println!("メッセージ送信エラー: {:?}", why);
        }
    }

    // BotがDiscordに接続完了したときに発火するイベント
    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} として接続が完了しました！", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    // .envファイルから環境変数（トークン）を読み込む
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