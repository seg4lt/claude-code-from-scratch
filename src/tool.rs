use std::collections::HashMap;

use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]

pub enum Tool {
    Function { function: ToolFunction },
}

impl Tool {
    pub fn read() -> Self {
        let file_path_param = ToolPropertiesInfo {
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
            function: ToolFunction {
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

    pub fn bash() -> Self {
        let command_param = ToolPropertiesInfo {
            ty: PropType::String,
            description: "The command to execute".to_string(),
        };
        let mut properties = HashMap::new();
        properties.insert("command".to_string(), command_param);

        let required = properties
            .keys()
            .map(|k| k.to_string())
            .collect::<Vec<String>>();

        let bash_tool: Tool = Tool::Function {
            function: ToolFunction {
                name: "Bash".to_string(),
                description: "Execute a shell command".to_string(),
                parameters: ToolParam {
                    ty: ToolParamType::Object,
                    properties,
                    required,
                },
            },
        };
        bash_tool
    }

    pub fn write() -> Self {
        let file_path_param = ToolPropertiesInfo {
            ty: PropType::String,
            description: "The path of the file to write to".to_string(),
        };
        let content = ToolPropertiesInfo {
            ty: PropType::String,
            description: "The content to write to the file".to_string(),
        };
        let mut properties = HashMap::new();
        properties.insert("file_path".to_string(), file_path_param);
        properties.insert("content".to_string(), content);

        let required = properties
            .keys()
            .map(|k| k.to_string())
            .collect::<Vec<String>>();

        let write_tool: Tool = Tool::Function {
            function: ToolFunction {
                name: "Write".to_string(),
                description: "Write content to a file".to_string(),
                parameters: ToolParam {
                    ty: ToolParamType::Object,
                    properties,
                    required,
                },
            },
        };
        write_tool
    }
}

#[derive(Serialize)]
pub struct ToolFunction {
    name: String,
    description: String,
    parameters: ToolParam,
}

#[derive(Serialize)]
pub struct ToolParam {
    #[serde(rename = "type")]
    ty: ToolParamType,
    properties: HashMap<String, ToolPropertiesInfo>,
    required: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolParamType {
    Object,
}

#[derive(Serialize)]
pub struct ToolPropertiesInfo {
    #[serde(rename = "type")]
    ty: PropType,
    description: String,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PropType {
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
