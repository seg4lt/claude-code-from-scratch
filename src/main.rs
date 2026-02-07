use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use dotenvy;
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::HashMap, env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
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

    eprintln!("Logs from your program will appear here!");

    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);
    }

    Ok(())
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Tool {
    Function { function: FunctionDefn },
}

impl Tool {
    fn read() -> Self {
        let file_path_param = ToolPropInfo {
            ty: PropType::String,
            description: "The path to the file to read".to_string(),
        };
        let mut properties = HashMap::new();
        properties.insert("file_path".to_string(), file_path_param);

        let required = properties
            .keys()
            .map(|k| k.to_string())
            .collect::<Vec<String>>();

        let read_tool: Tool = Tool::Function {
            function: FunctionDefn {
                name: "Read".to_string(),
                description: "Read and return the contents of a file".to_string(),
                parameters: ToolParam {
                    ty: ToolParamType::Object,
                    properties,
                    required,
                },
            },
        };
        read_tool
    }
}

#[derive(Serialize)]
struct FunctionDefn {
    name: String,
    description: String,
    parameters: ToolParam,
}

#[derive(Serialize)]
struct ToolParam {
    #[serde(rename = "type")]
    ty: ToolParamType,
    properties: HashMap<String, ToolPropInfo>,
    required: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum ToolParamType {
    Object,
}
#[derive(Serialize)]
struct ToolPropInfo {
    #[serde(rename = "type")]
    ty: PropType,
    description: String,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum PropType {
    String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_tool() {
        let read_tool = Tool::read();
        let expected_json = r#"{
  "type": "function",
  "function": {
    "name": "Read",
    "description": "Read and return the contents of a file",
    "parameters": {
      "type": "object",
      "properties": {
        "file_path": {
          "type": "string",
          "description": "The path to the file to read"
        }
      },
      "required": [
        "file_path"
      ]
    }
  }
}"#;
        assert_eq!(
            serde_json::to_string_pretty(&read_tool).unwrap(),
            expected_json
        );
    }
}

/*
{
  "type": "function",
  "function": {
    "name": "Read",
    "description": "Read and return the contents of a file",
    "parameters": {
      "type": "object",
      "properties": {
        "file_path": {
          "type": "string",
          "description": "The path to the file to read"
        }
      },
      "required": ["file_path"]
    }
  }
}
 */
