use serenity::all::{Context, EventHandler, GatewayIntents, Message};
use serenity::async_trait;
use serenity::Client;
use std::env;

// イベントハンドラを定義する空の構造体
pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        // 絶対条件：Bot自身の発言は完全に無視する（無限ループ防止）
        if msg.author.bot {
            return;
        }

        // ゼロ幅スペースを送信し、透明な区切りを作る
        let invisible_separator = "\u{200B}";

        if let Err(why) = msg.channel_id.say(&ctx.http, invisible_separator).await {
            println!("エラー: 透明な区切りの送信に失敗しました: {:?}", why);
        }
    }
}

#[tokio::main]
async fn main() {
    // トークンは環境変数から取得する（ハードコードの回避）
    let token = env::var("DISCORD_TOKEN")
        .expect("環境変数 DISCORD_TOKEN が設定されていません");

    // 必要なインテント（権限）の指定
    // メッセージの送受信イベントを監視するために必須
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    // クライアントの構築
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("クライアントの作成に失敗しました");

    println!("Splitter として接続を開始します...");

    // Botの起動
    if let Err(why) = client.start().await {
        println!("クライアントの実行中に致命的なエラーが発生しました: {:?}", why);
    }
}