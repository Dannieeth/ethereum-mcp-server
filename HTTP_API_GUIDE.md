# HTTP API 使用指南

## 🌐 概述

Ethereum MCP Server 现在支持两种运行模式：

1. **stdio 模式**（默认）- 通过 stdin/stdout 通信，符合 MCP 标准协议
2. **HTTP 模式**（新增）- 提供 HTTP JSON-RPC API，便于远程调用和集成

## 🚀 快速开始

### 启动 HTTP 服务器

```bash
# 使用默认配置（监听 127.0.0.1:3000）
cargo run --release -- --mode http

# 或指定地址和端口
cargo run --release -- --mode http --host 0.0.0.0 --port 8080
```

**输出**:
```
INFO ethernet_mcp_server: Ethereum MCP Server v0.1.1
INFO ethernet_mcp_server: Mode: Http
INFO ethernet_mcp_server: Starting in HTTP mode...
INFO ethernet_mcp_server: HTTP server listening on 127.0.0.1:3000
```

### 命令行参数

```bash
# 查看帮助
cargo run --release -- --help

# 输出:
# Usage: ethereum-mcp-server [OPTIONS]
#
# Options:
#   -m, --mode <MODE>    服务器运行模式 [default: stdio] [possible values: stdio, http]
#       --host <HOST>    HTTP 服务器监听地址 [default: 127.0.0.1]
#   -p, --port <PORT>    HTTP 服务器监听端口 [default: 3000]
#   -h, --help           Print help
#   -V, --version        Print version
```

## 📡 API 端点

### 1. JSON-RPC 端点

**POST** `/rpc`

接受标准的 JSON-RPC 2.0 请求。

#### 请求格式

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "METHOD_NAME",
  "params": {...}
}
```

#### 响应格式

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {...}
}
```

### 2. 健康检查端点

**GET** `/health`

检查服务器是否正常运行。

#### 响应示例

```json
{
  "status": "healthy",
  "service": "ethereum-mcp-server",
  "version": "0.1.1"
}
```

## 📝 使用示例

### 使用 curl

#### 1. 健康检查

```bash
curl http://localhost:3000/health
```

**响应**:
```json
{
  "status": "healthy",
  "service": "ethereum-mcp-server",
  "version": "0.1.1"
}
```

#### 2. 列出可用工具

```bash
curl -X POST http://localhost:3000/rpc \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/list",
    "params": {}
  }'
```

**响应**:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "tools": [
      {
        "name": "get_balance",
        "description": "Query ETH and ERC20 token balances...",
        "input_schema": {...}
      },
      ...
    ]
  }
}
```

#### 3. 查询余额

```bash
curl -X POST http://localhost:3000/rpc \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 2,
    "method": "tools/call",
    "params": {
      "name": "get_balance",
      "arguments": {
        "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
      }
    }
  }'
```

**响应**:
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "{\"wallet_address\":\"0xd8dA...\",\"balance_formatted\":\"1.5 ETH\",...}"
      }
    ]
  }
}
```

#### 4. 查询代币价格

```bash
curl -X POST http://localhost:3000/rpc \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 3,
    "method": "tools/call",
    "params": {
      "name": "get_token_price",
      "arguments": {
        "token": "ETH"
      }
    }
  }'
```

#### 5. 模拟代币交换

```bash
curl -X POST http://localhost:3000/rpc \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 4,
    "method": "tools/call",
    "params": {
      "name": "swap_tokens",
      "arguments": {
        "from_token": "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48",
        "to_token": "0x6B175474E89094C44Da98b954EedeAC495271d0F",
        "amount": "100",
        "slippage_tolerance": 0.5
      }
    }
  }'
```

### 使用 Python

```python
import requests
import json

BASE_URL = "http://localhost:3000"

def call_rpc(method, params=None):
    """调用 JSON-RPC 方法"""
    payload = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params or {}
    }

    response = requests.post(f"{BASE_URL}/rpc", json=payload)
    return response.json()

# 1. 健康检查
health = requests.get(f"{BASE_URL}/health").json()
print("Health:", health)

# 2. 列出工具
tools = call_rpc("tools/list")
print("Available tools:", [t["name"] for t in tools["result"]["tools"]])

# 3. 查询余额
balance = call_rpc("tools/call", {
    "name": "get_balance",
    "arguments": {
        "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    }
})
print("Balance result:", balance)

# 4. 查询价格
price = call_rpc("tools/call", {
    "name": "get_token_price",
    "arguments": {
        "token": "ETH"
    }
})
print("Price result:", price)
```

### 使用 JavaScript/Node.js

```javascript
const axios = require('axios');

const BASE_URL = 'http://localhost:3000';

async function callRpc(method, params = {}) {
  const payload = {
    jsonrpc: '2.0',
    id: 1,
    method,
    params
  };

  const response = await axios.post(`${BASE_URL}/rpc`, payload);
  return response.data;
}

async function main() {
  // 1. 健康检查
  const health = await axios.get(`${BASE_URL}/health`);
  console.log('Health:', health.data);

  // 2. 列出工具
  const tools = await callRpc('tools/list');
  console.log('Available tools:', tools.result.tools.map(t => t.name));

  // 3. 查询余额
  const balance = await callRpc('tools/call', {
    name: 'get_balance',
    arguments: {
      wallet_address: '0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045'
    }
  });
  console.log('Balance:', balance);

  // 4. 查询价格
  const price = await callRpc('tools/call', {
    name: 'get_token_price',
    arguments: {
      token: 'ETH'
    }
  });
  console.log('Price:', price);
}

main().catch(console.error);
```

### 使用 Postman

1. **创建新请求**
   - Method: `POST`
   - URL: `http://localhost:3000/rpc`
   - Headers: `Content-Type: application/json`

2. **Body** (选择 raw JSON):
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "get_balance",
    "arguments": {
      "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    }
  }
}
```

3. **发送请求**并查看响应

## 🔧 配置

### 环境变量

HTTP 模式使用与 stdio 模式相同的环境变量（通过 `.env` 文件）：

```env
RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
PRIVATE_KEY=0x...
LOG_LEVEL=info
PRICE_CACHE_TTL_SECS=60
CACHE_MAX_CAPACITY=1000
```

### 启动选项

```bash
# 默认配置（stdio 模式）
cargo run --release

# HTTP 模式，默认端口 3000
cargo run --release -- --mode http

# HTTP 模式，自定义端口
cargo run --release -- --mode http --port 8080

# HTTP 模式，监听所有接口
cargo run --release -- --mode http --host 0.0.0.0 --port 8080
```

## 🔒 安全性

### 生产部署建议

1. **使用反向代理**（Nginx/Caddy）
   ```nginx
   server {
       listen 443 ssl;
       server_name api.example.com;

       location / {
           proxy_pass http://127.0.0.1:3000;
           proxy_set_header Host $host;
           proxy_set_header X-Real-IP $remote_addr;
       }
   }
   ```

2. **启用 HTTPS**
   - 使用 Let's Encrypt 获取免费证书
   - 配置 SSL/TLS

3. **添加身份验证**
   - API Key 验证
   - JWT Token
   - OAuth 2.0

4. **速率限制**
   - 使用反向代理限流
   - 或添加中间件

5. **防火墙规则**
   ```bash
   # 只允许特定 IP 访问
   sudo ufw allow from 1.2.3.4 to any port 3000
   ```

### CORS 配置

当前配置为 `permissive`（允许所有源）。生产环境建议修改：

```rust
// src/mcp/http_server.rs
.layer(CorsLayer::new()
    .allow_origin("https://your-frontend.com".parse::<HeaderValue>().unwrap())
    .allow_methods([Method::GET, Method::POST])
    .allow_headers([CONTENT_TYPE]))
```

## 🐛 调试

### 启用调试日志

```bash
RUST_LOG=debug cargo run --release -- --mode http
```

### 测试连接

```bash
# 快速测试
curl -v http://localhost:3000/health

# 测试 JSON-RPC
curl -X POST http://localhost:3000/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"ping","params":{}}'
```

## 📊 性能

### 并发处理

HTTP 服务器基于 `axum` + `tokio`，支持高并发：
- 异步处理所有请求
- 自动连接池管理
- 缓存减少 RPC 调用

### 基准测试

```bash
# 使用 wrk 进行压力测试
wrk -t4 -c100 -d30s http://localhost:3000/health

# 使用 Apache Bench
ab -n 1000 -c 10 http://localhost:3000/health
```

## 🔄 对比：stdio vs HTTP

| 特性 | stdio 模式 | HTTP 模式 |
|------|-----------|----------|
| **协议** | stdin/stdout | HTTP REST |
| **适用场景** | 本地调用、MCP 客户端 | 远程调用、Web 集成 |
| **网络** | 本地进程 | TCP/IP |
| **并发** | 单线程顺序处理 | 多线程并发处理 |
| **调试** | 需要管道工具 | 可用浏览器/Postman |
| **安全** | 进程隔离 | 需要网络安全配置 |
| **JSON 格式** | 必须单行 | 支持格式化（多行） |

## 📚 相关文档

- [QUICKSTART.md](QUICKSTART.md) - stdio 模式快速开始
- [JSON_FORMAT_GUIDE.md](JSON_FORMAT_GUIDE.md) - JSON 格式说明
- [README.md](README.md) - 项目概述

## ❓ 常见问题

### Q: 可以同时运行两种模式吗？

**A**: 不可以。每次只能选择一种模式。如果需要同时提供两种接口，可以启动两个实例：

```bash
# Terminal 1: stdio 模式
cargo run --release

# Terminal 2: HTTP 模式
cargo run --release -- --mode http --port 3000
```

### Q: HTTP 模式支持 WebSocket 吗？

**A**: 当前版本不支持。未来可能添加 WebSocket 支持用于实时推送。

### Q: 如何在 Docker 中运行 HTTP 模式？

**A**:
```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/ethereum-mcp-server /usr/local/bin/
EXPOSE 3000
CMD ["ethereum-mcp-server", "--mode", "http", "--host", "0.0.0.0"]
```

```bash
docker build -t eth-mcp-server .
docker run -p 3000:3000 --env-file .env eth-mcp-server
```

---

**版本**: v0.1.1+
**最后更新**: 2025-10-22
