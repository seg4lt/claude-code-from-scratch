use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use color_eyre::eyre::WrapErr;
use dotenvy;
use serde_json::{Value, json};
use std::{env, process};

use crate::{
    tool::Tool,
    tool_call::{ToolCall, ToolCallType},
};

mod tool;
mod tool_call;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    dotenvy::dotenv().ok();
    // unsafe {
    //     std::env::set_var("RUST_LOG", "debug");
    // }
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });
    let model =
        env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "anthropic/claude-haiku-4.5".to_string());

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);
    let tools = vec![Tool::read()];

    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": model,
            "tools": tools,
        }))
        .await?;

    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        if content.len() != 0 {
            println!("{}", content);
        }
    }
    if let Some(tool_calls) = response["choices"][0]["message"]["tool_calls"].as_array() {
        for tool_call_value in tool_calls {
            let tool_call = ToolCall::parse_from_value(tool_call_value)?;
            match tool_call {
                ToolCallType::Read(r) => {
                    match std::fs::read_to_string(r.file_path) {
                        Ok(c) => println!("{}", c),
                        Err(e) => eprintln!("{:?}", e),
                    };
                }
            }
        }
    } else {
        tracing::debug!("No tool calls found in the response");
    }

    Ok(())
}
