# 快速开始指南

## 5分钟快速上手

### 1. 前置要求

确保已安装 Rust（1.70+）：

```bash
# 检查 Rust 版本
rustc --version

# 如果未安装，访问 https://rustup.rs 安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. 配置环境变量

```bash
# 复制环境配置模板
cp .env.example .env

# 编辑 .env 文件
vim .env
```

最小配置（替换为你的 API key）：

```env
RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
PRIVATE_KEY=0x0000000000000000000000000000000000000000000000000000000000000001
```

**获取免费 RPC endpoint：**
- Alchemy: https://www.alchemy.com （注册后获取 API key）
- Infura: https://www.infura.io
- 公共节点（有限流）: https://eth.llamarpc.com

### 3. 构建和运行

```bash
# 构建项目（首次运行会下载依赖，可能需要几分钟）
cargo build --release

# 运行服务器
cargo run --release
```

服务器启动后会输出：

```
INFO ethereum_mcp_server: Ethereum MCP Server v0.1.0
INFO ethereum_mcp_server: Configuration loaded successfully
INFO ethereum_mcp_server: Connected to Ethereum network, chain_id: 1
INFO ethereum_mcp_server: MCP server ready, waiting for requests on stdin...
```

### 4. 测试 MCP 调用

服务器通过 **stdin/stdout** 通信。你可以手动发送 JSON-RPC 请求进行测试。

#### 方法 1：使用 echo + 管道

```bash
# 查询工具列表
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' | cargo run --release

# 查询 Vitalik 地址的 ETH 余额
echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' | cargo run --release

# 查询 ETH 价格
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}' | cargo run --release
```

#### 方法 2：使用文件输入

创建 `test_request.json`：

```json
{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}
```

运行：

```bash
cargo run --release < test_request.json
```

#### 方法 3：交互式测试（推荐）

使用脚本测试（创建 `test.sh`）：

```bash
#!/bin/bash

# 启动服务器在后台
cargo run --release &
SERVER_PID=$!

# 等待服务器启动
sleep 2

# 发送测试请求
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' >&3
read -u 3 response
echo "Response: $response"

# 关闭服务器
kill $SERVER_PID
```

### 5. 验证功能

> ⚠️ **重要**: MCP 服务器要求每个 JSON-RPC 请求必须是**单行格式**。多行格式的 JSON 会导致解析错误。

#### 测试 1：查询余额

**请求**（单行格式）：
```bash
echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' | cargo run --release
```

**预期响应**包含：
- `wallet_address` - 钱包地址
- `balance_formatted` - 格式化余额（如 "1.5 ETH"）
- `token_symbol` - 代币符号（"ETH"）

#### 测试 2：查询价格

**请求**（单行格式）：
```bash
echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}' | cargo run --release
```

**预期响应**包含：
- `usd_price` - USD 价格（如 2450.75）
- `round_id` - Chainlink 轮次 ID（字符串格式）
- `updated_at` - 更新时间
- `is_stale` - 数据是否过期（false）

#### 测试 3：模拟交换

**请求**（USDC -> DAI，单行格式）：
```bash
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"swap_tokens","arguments":{"from_token":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48","to_token":"0x6B175474E89094C44Da98b954EedeAC495271d0F","amount":"100","slippage_tolerance":0.5}}}' | cargo run --release
```

**预期响应**包含：
- `amount_out_formatted` - 预估输出
- `price_impact` - 价格影响百分比
- `gas_cost_eth` - Gas 成本

---

### 💡 格式化 JSON 的技巧

如果你想编写可读的 JSON，可以：

**方法 1：使用文件**
```bash
# 创建 request.json（可以多行格式）
cat > request.json << 'EOF'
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
EOF

# 压缩并发送
jq -c . request.json | cargo run --release
```

**方法 2：使用 jq 压缩**
```bash
# 先写多行 JSON，再用 jq 压缩
echo '{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/list",
  "params": {}
}' | jq -c . | cargo run --release
```

**方法 3：使用 Python**
```bash
python3 -c 'import json; print(json.dumps({
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/list",
    "params": {}
}))' | cargo run --release
```

## 常见问题

### Q1: RPC URL 连接失败

**错误**：`Failed to create provider`

**解决**：
1. 检查 RPC_URL 是否正确
2. 确认 API key 有效
3. 尝试使用公共节点测试：`https://eth.llamarpc.com`

### Q2: 私钥格式错误

**错误**：`PRIVATE_KEY must start with 0x and be 66 characters long`

**解决**：
确保私钥格式为：`0x` + 64个十六进制字符

示例（测试用，不要在生产使用）：
```
0x0000000000000000000000000000000000000000000000000000000000000001
```

### Q3: 代币价格未找到

**错误**：`Chainlink price feed not found for token`

**解决**：
查看 `src/providers/chainlink.rs` 中预配置的代币列表。当前支持：
- ETH, BTC, USDC, USDT, DAI, LINK, UNI, AAVE, WBTC

### Q4: 编译错误

**错误**：`failed to resolve: use of undeclared crate`

**解决**：
```bash
# 清理并重新构建
cargo clean
cargo build --release
```

### Q5: 缓存不工作

**检查**：
查看日志中是否有 "Cache hit" / "Cache miss"：

```bash
RUST_LOG=debug cargo run --release
```

## 性能测试

### 测试缓存效果

第一次查询（冷启动）：
```bash
time echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}' | cargo run --release
```

第二次查询（应该从缓存返回，更快）：
```bash
time echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}' | cargo run --release
```

### 测试并发性能

使用 GNU parallel（如果已安装）：

```bash
# 并发10个请求
seq 10 | parallel -j10 'echo "{\"jsonrpc\":\"2.0\",\"id\":{},\"method\":\"tools/list\",\"params\":{}}" | cargo run --release'
```

## 下一步

- 阅读 [README.md](./README.md) 了解完整功能
- 查看 [IMPLEMENTATION_SUMMARY.md](./IMPLEMENTATION_SUMMARY.md) 了解架构设计
- 修改代码以支持更多代币或链
- 集成到你的 AI agent 工作流

## 开发模式

启用调试日志：

```bash
RUST_LOG=debug cargo run
```

自动重新编译（需要 cargo-watch）：

```bash
# 安装 cargo-watch
cargo install cargo-watch

# 监听文件变化并自动重新构建
cargo watch -x run
```

## 生产部署建议

1. **使用付费 RPC 节点**（Alchemy Pro、Infura）
2. **配置 Redis 缓存**（替换 moka）
3. **启用速率限制**
4. **使用环境变量管理私钥**（或 AWS KMS）
5. **监控日志和错误**
6. **设置健康检查端点**

---

**需要帮助？** 查看 [README.md](./README.md) 或提交 issue。
