//! Ethereum MCP Server
//!
//! Model Context Protocol server for Ethereum blockchain operations
//! - Query ETH and ERC20 token balances
//! - Get token prices from Chainlink oracles
//! - Simulate token swaps on Uniswap V2

pub mod config;
pub mod contracts;
pub mod error;
pub mod mcp;
pub mod providers;
pub mod services;
pub mod utils;

pub use config::Config;
pub use error::{Error, Result};
pub use mcp::{AppState, HttpServer, HttpServerConfig, McpServer};
