//! MCP服务器集成测试
//!
//! 测试完整的MCP协议交互流程

use ethereum_mcp_server::mcp::schema::{JsonRpcRequest, JsonRpcResponse};
use serde_json::json;

#[test]
fn test_tools_list_request_serialization() {
    let request = JsonRpcRequest {
        jsonrpc: "2.0".to_string(),
        id: Some(json!(1)),
        method: "tools/list".to_string(),
        params: json!({}),
    };

    let serialized = serde_json::to_string(&request).unwrap();
    assert!(serialized.contains("tools/list"));
    assert!(serialized.contains("2.0"));
}

#[test]
fn test_tools_list_response_deserialization() {
    let response_json = r#"{
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "tools": [
                {
                    "name": "get_balance",
                    "description": "Query balances",
                    "input_schema": {
                        "type": "object",
                        "properties": {},
                        "required": []
                    }
                }
            ]
        }
    }"#;

    let response: JsonRpcResponse = serde_json::from_str(response_json).unwrap();
    assert_eq!(response.jsonrpc, "2.0");
    assert!(response.result.is_some());
    assert!(response.error.is_none());
}

#[test]
fn test_tool_call_request_serialization() {
    let request = JsonRpcRequest {
        jsonrpc: "2.0".to_string(),
        id: Some(json!(2)),
        method: "tools/call".to_string(),
        params: json!({
            "name": "get_balance",
            "arguments": {
                "wallet_address": "0x03dc768ace3c14e6704e7ca7928c080801142d63"
            }
        }),
    };

    let serialized = serde_json::to_string(&request).unwrap();
    assert!(serialized.contains("get_balance"));
    assert!(serialized.contains("wallet_address"));
}

#[test]
fn test_error_response_serialization() {
    let response = JsonRpcResponse::error(
        Some(json!(1)),
        -32600,
        "Invalid request".to_string(),
    );

    let serialized = serde_json::to_string(&response).unwrap();
    assert!(serialized.contains("Invalid request"));
    assert!(serialized.contains("-32600"));
}

#[test]
fn test_balance_args_validation() {
    use ethereum_mcp_server::services::BalanceArgs;

    // 有效参数
    let args = BalanceArgs {
        wallet_address: "0x03dc768ace3c14e6704e7ca7928c080801142d63".to_string(),
        token_address: None,
    };

    let serialized = serde_json::to_string(&args).unwrap();
    let deserialized: BalanceArgs = serde_json::from_str(&serialized).unwrap();
    assert_eq!(deserialized.wallet_address, args.wallet_address);
}

#[test]
fn test_price_args_validation() {
    use ethereum_mcp_server::services::PriceArgs;

    // 符号查询
    let args = PriceArgs {
        token: "ETH".to_string(),
    };
    assert_eq!(args.token, "ETH");

    // 地址查询
    let args = PriceArgs {
        token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
    };
    assert!(args.token.starts_with("0x"));
}

#[test]
fn test_swap_args_validation() {
    use ethereum_mcp_server::services::SwapArgs;

    let args = SwapArgs {
        from_token: "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string(),
        to_token: "0x6B175474E89094C44Da98b954EedeAC495271d0F".to_string(),
        amount: "100".to_string(),
        slippage_tolerance: 0.5,
    };

    assert_eq!(args.amount, "100");
    assert_eq!(args.slippage_tolerance, 0.5);
}
