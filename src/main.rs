use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;
use std::env;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    // メッセージを受信したときに発火するイベント
    async fn message(&self, ctx: Context, msg: Message) {
        // 1. 送信者がBot自身、または他のBotの場合は無視（無限ループ防止）
        if msg.author.bot {
            return;
        }

        // 2. 「ーーー」を送信する
        if let Err(why) = msg.channel_id.say(&ctx.http, "ーーー").await {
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
    // .envファイルから環境変数を読み込む（失敗してもエラーで止めない）
    let _ = dotenv::dotenv();

    // トークンが取得できない場合はプログラムを終了させる
    let token = env::var("DISCORD_TOKEN").expect("DISCORD_TOKENが設定されていません。環境変数または.envを確認してください。");

    // メッセージ内容を読み取るための権限（インテント）を設定
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    // クライアントの構築
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("クライアントの作成に失敗しました");

    // Botの起動
    if let Err(why) = client.start().await {
        println!("クライアント実行時エラー: {:?}", why);
    }
}