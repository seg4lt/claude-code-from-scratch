use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use dotenvy;
use serde_json::{Value, json};
use std::{
    env,
    process::{self, Command},
};

use crate::{
    message::{Message, Role},
    tool::Tool,
    tool_call::{ToolCall, ToolCallType},
};

mod message;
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
    let tools = vec![Tool::read(), Tool::write(), Tool::bash()];

    let mut messages: Vec<Message> = Vec::with_capacity(100);
    messages.push(Message {
        role: Role::User,
        content: Some(args.prompt),
        tool_call_id: None,
        tool_calls: None,
    });

    loop {
        let mut tool_called = false;
        let mut no_message = false;

        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": model,
                "tools": tools,
            }))
            .await?;

        let response_message = &response["choices"][0]["message"];
        let finish_reason = response_message["finish_reason"].as_str();
        let assistant_content = response_message["content"]
            .as_str()
            .filter(|content| !content.is_empty())
            .map(|content| content.to_string());

        if let Some(tool_calls) = response_message["tool_calls"]
            .as_array()
            .filter(|calls| !calls.is_empty())
        {
            tool_called = true;
            messages.push(Message {
                role: Role::Assistant,
                content: assistant_content.clone(),
                tool_call_id: None,
                tool_calls: Some(tool_calls.clone()),
            });

            for tool_call_value in tool_calls {
                let tool_call = ToolCall::parse_from_value(tool_call_value)?;
                match tool_call {
                    ToolCallType::Bash(b) => {
                        let out = Command::new("bash").arg("-c").arg(b.command).output()?;
                        let mut tool_output = String::new();
                        tool_output.push_str(&String::from_utf8_lossy(&out.stdout));
                        tool_output.push_str(&String::from_utf8_lossy(&out.stderr));
                        messages.push(Message {
                            role: Role::Tool,
                            content: Some(tool_output),
                            tool_call_id: b.tool_call_id,
                            tool_calls: None,
                        });
                    }
                    ToolCallType::Read(read_tool_call) => {
                        let tool_output = match std::fs::read_to_string(&read_tool_call.file_path) {
                            Ok(c) => c,
                            Err(e) => format!("Error reading {}: {}", read_tool_call.file_path, e),
                        };

                        messages.push(Message {
                            role: Role::Tool,
                            content: Some(tool_output),
                            tool_call_id: read_tool_call.tool_call_id,
                            tool_calls: None,
                        });
                    }
                    ToolCallType::Write(w) => {
                        let tool_output = match std::fs::write(&w.file_path, w.content) {
                            Ok(_) => "Created the file".to_string(),
                            Err(e) => format!("Error writing file {}: {}", w.file_path, e),
                        };
                        messages.push(Message {
                            role: Role::Tool,
                            content: Some(tool_output),
                            tool_call_id: w.tool_call_id,
                            tool_calls: None,
                        });
                    }
                }
            }
        }

        if let Some(print_content) = &assistant_content
            && print_content.trim().len() > 0
        {
            if !tool_called {
                println!("{}", print_content.trim());
            }
        } else {
            no_message = true;
        }

        messages.push(Message {
            role: Role::Assistant,
            content: assistant_content,
            tool_call_id: None,
            tool_calls: None,
        });

        if (!tool_called && !no_message) || Some("stop") == finish_reason {
            break;
        }
    }
    Ok(())
}
