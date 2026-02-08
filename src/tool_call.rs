use color_eyre::eyre::{WrapErr, bail};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ToolCall {
    Function {
        #[allow(unused)]
        id: String,
        function: FunctionCall,
    },
}

impl ToolCall {
    pub fn parse_from_value(value: &Value) -> color_eyre::Result<ToolCallType> {
        let response: ToolCall =
            serde_json::from_value(value.clone()).wrap_err("Failed to parse tool_call payload")?;
        match &response {
            ToolCall::Function { function, id } => match function.name.as_str() {
                "Read" => {
                    let mut param: ReadToolCallParam = serde_json::from_str(&function.arguments)
                        .wrap_err("Failed to parse Read tool arguments")?;
                    param.tool_call_id = Some(id.clone());
                    Ok(ToolCallType::Read(param))
                }
                "Write" => {
                    let mut param: WriteToolCallParam =
                        serde_json::from_str(&function.arguments)
                            .wrap_err("failed to parse write tool arguments")?;
                    param.tool_call_id = Some(id.clone());
                    Ok(ToolCallType::Write(param))
                }
                "Bash" => {
                    let mut param: BashToolCallParam = serde_json::from_str(&function.arguments)
                        .wrap_err("Failed to parse bash tool arguments")?;
                    param.tool_call_id = Some(id.clone());
                    Ok(ToolCallType::Bash(param))
                }
                _ => {
                    bail!("Unknown function name: {}", function.name);
                }
            },
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, PartialEq)]
pub enum ToolCallType {
    Read(ReadToolCallParam),
    Write(WriteToolCallParam),
    Bash(BashToolCallParam),
}

#[derive(Deserialize, Debug, PartialEq)]
pub struct ReadToolCallParam {
    pub tool_call_id: Option<String>,
    pub file_path: String,
}
#[derive(Deserialize, Debug, PartialEq)]
pub struct BashToolCallParam {
    pub tool_call_id: Option<String>,
    pub command: String,
}

#[derive(Deserialize, Debug, PartialEq)]
pub struct WriteToolCallParam {
    pub tool_call_id: Option<String>,
    pub file_path: String,
    pub content: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_from_value() {
        let tool_call_value = json!({
            "id": "call_abc123",
            "type": "function",
            "function": {
                "name": "Read",
                "arguments": "{\"file_path\": \"/path/to/file.txt\"}"
            }
        });

        let parsed = ToolCall::parse_from_value(&tool_call_value).unwrap();

        assert_eq!(
            parsed,
            ToolCallType::Read(ReadToolCallParam {
                file_path: "/path/to/file.txt".to_string(),
                tool_call_id: Some("call_abc123".to_string()),
            })
        );
    }

    #[test]
    fn test_read_tool_defn_serialization() {
        let tool_str = r#"[
    {
        "id": "call_abc123",
        "type": "function",
        "function": {
            "name": "Read",
            "arguments": "{\"file_path\": \"/path/to/file.txt\"}"
        }
    }
]"#;
        let response: Vec<ToolCall> = serde_json::from_str(tool_str).unwrap();

        let read_param: Vec<ToolCallType> = response
            .iter()
            .map(|t| match &t {
                ToolCall::Function { id, function } => match function.name.as_str() {
                    "Read" => {
                        let mut param: ReadToolCallParam =
                            serde_json::from_str(&function.arguments).unwrap();
                        param.tool_call_id = Some(id.clone());
                        ToolCallType::Read(param)
                    }
                    _ => panic!("Unknown function name: {}", function.name),
                },
            })
            .collect();

        assert_eq!(read_param.len(), 1);
        assert_eq!(
            read_param[0],
            ToolCallType::Read(ReadToolCallParam {
                file_path: "/path/to/file.txt".to_string(),
                tool_call_id: Some("call_abc123".to_string())
            })
        );
    }
}
