//! MCP Schema定义
//!
//! 定义MCP协议的请求、响应和工具schema

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC 2.0 请求
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

/// JSON-RPC 2.0 响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// JSON-RPC 2.0 错误
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl JsonRpcResponse {
    /// 创建成功响应
    pub fn success(id: Option<Value>, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    /// 创建错误响应
    pub fn error(id: Option<Value>, code: i32, message: String) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message,
                data: None,
            }),
        }
    }
}

/// MCP工具列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsListResponse {
    pub tools: Vec<Tool>,
}

/// MCP工具定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: ToolInputSchema,
}

/// 工具输入Schema（JSON Schema）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInputSchema {
    #[serde(rename = "type")]
    pub schema_type: String,
    pub properties: Value,
    pub required: Vec<String>,
}

/// 获取工具定义列表
pub fn get_tools_list() -> Vec<Tool> {
    vec![
        Tool {
            name: "get_balance".to_string(),
            description: "Query ETH and ERC20 token balances for a wallet address".to_string(),
            input_schema: ToolInputSchema {
                schema_type: "object".to_string(),
                properties: serde_json::json!({
                    "wallet_address": {
                        "type": "string",
                        "description": "The wallet address to query (0x...)"
                    },
                    "token_address": {
                        "type": "string",
                        "description": "Optional: ERC20 token contract address. If not provided, returns ETH balance"
                    }
                }),
                required: vec!["wallet_address".to_string()],
            },
        },
        Tool {
            name: "get_token_price".to_string(),
            description: "Get current token price in USD and ETH from Chainlink price feeds"
                .to_string(),
            input_schema: ToolInputSchema {
                schema_type: "object".to_string(),
                properties: serde_json::json!({
                    "token": {
                        "type": "string",
                        "description": "Token symbol (e.g., 'ETH', 'BTC') or contract address (0x...)"
                    }
                }),
                required: vec!["token".to_string()],
            },
        },
        Tool {
            name: "swap_tokens".to_string(),
            description:
                "Simulate a token swap on Uniswap V2 and return estimated output and gas costs"
                    .to_string(),
            input_schema: ToolInputSchema {
                schema_type: "object".to_string(),
                properties: serde_json::json!({
                    "from_token": {
                        "type": "string",
                        "description": "Source token address (0x...)"
                    },
                    "to_token": {
                        "type": "string",
                        "description": "Destination token address (0x...)"
                    },
                    "amount": {
                        "type": "string",
                        "description": "Amount to swap in source token units (e.g., '100' for 100 tokens)"
                    },
                    "slippage_tolerance": {
                        "type": "number",
                        "description": "Slippage tolerance percentage (0-100, e.g., 0.5 for 0.5%)"
                    }
                }),
                required: vec![
                    "from_token".to_string(),
                    "to_token".to_string(),
                    "amount".to_string(),
                    "slippage_tolerance".to_string(),
                ],
            },
        },
    ]
}

/// MCP工具调用请求
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolCallRequest {
    pub name: String,
    pub arguments: Value,
}

/// MCP工具调用响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallResponse {
    pub content: Vec<ToolContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

/// 工具响应内容
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolContent {
    #[serde(rename = "type")]
    pub content_type: String,
    pub text: String,
}

impl ToolCallResponse {
    /// 创建成功响应
    pub fn success(result: Value) -> Self {
        Self {
            content: vec![ToolContent {
                content_type: "text".to_string(),
                text: serde_json::to_string_pretty(&result).unwrap_or_default(),
            }],
            is_error: Some(false),
        }
    }

    /// 创建错误响应
    pub fn error(message: String) -> Self {
        Self {
            content: vec![ToolContent {
                content_type: "text".to_string(),
                text: format!("Error: {}", message),
            }],
            is_error: Some(true),
        }
    }
}
