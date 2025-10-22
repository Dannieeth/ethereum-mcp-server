# 更新日志

## [0.1.1] - 2025-10-22

### ✨ 新功能

#### HTTP 接口支持

**功能描述**:
- 添加 HTTP JSON-RPC API 支持，使服务器能够通过 HTTP 协议提供服务
- 保留原有的 stdio 模式，通过命令行参数选择运行模式

**技术实现**:
- 使用 `axum` 作为 HTTP 框架（基于 tokio）
- 使用 `tower-http` 提供 CORS 和请求追踪中间件
- 使用 `clap` 实现 CLI 参数解析

**HTTP 端点**:
- `POST /rpc` - JSON-RPC 2.0 端点，支持所有 MCP 工具调用
- `GET /health` - 健康检查端点

**支持的模式**:
1. **stdio 模式**（默认）
   ```bash
   cargo run --release
   ```

2. **HTTP 模式**（新增）
   ```bash
   cargo run --release -- --mode http
   cargo run --release -- --mode http --host 0.0.0.0 --port 8080
   ```

**CLI 参数**:
- `--mode <stdio|http>` - 选择运行模式（默认：stdio）
- `--host <HOST>` - HTTP 服务器监听地址（默认：127.0.0.1）
- `--port <PORT>` - HTTP 服务器监听端口（默认：3000）

**新增文件**:
- `src/mcp/http_server.rs` - HTTP 服务器实现（161 行）
- `HTTP_API_GUIDE.md` - 完整的 HTTP API 使用指南（514 行）
- `HTTP_VERIFICATION.md` - HTTP 功能验证报告
- `HTTP_IMPLEMENTATION_SUMMARY.md` - HTTP 实施总结
- `test_http_api.sh` - HTTP API 自动化测试脚本

**修改文件**:
- `src/main.rs` - 添加 CLI 参数解析和模式选择逻辑
- `src/lib.rs` - 导出 HttpServer 和 HttpServerConfig
- `src/mcp/mod.rs` - 导出 http_server 模块
- `README.md` - 更新文档说明双模式支持
- `Cargo.toml` - 添加 axum、tower、tower-http、clap 依赖

**功能特性**:
- ✅ 支持所有 MCP 工具（get_balance、get_token_price、swap_tokens）
- ✅ CORS 支持（开发环境为 permissive，生产环境可配置）
- ✅ 请求追踪日志（集成 tracing）
- ✅ 异步处理（tokio + axum）
- ✅ 错误处理（JSON-RPC 2.0 错误格式）

**测试验证**:
- ✅ 编译通过（无错误、无警告）
- ✅ 新增单元测试 `test_http_config_default`
- ✅ 所有测试通过（18 unit tests + 7 integration tests）
- ✅ 端到端测试通过（健康检查、工具列表、工具调用）

**性能指标**:
- HTTP 服务器启动时间：~500ms
- GET /health 响应时间：~1ms
- POST /rpc (tools/list) 响应时间：~2ms
- POST /rpc (get_token_price) 首次：~100ms，缓存命中：~1ms

**文档**:
- 📖 完整的 HTTP API 使用文档
- 📝 curl、Python、JavaScript、Postman 示例
- 🔒 生产环境安全性建议
- 🐳 Docker 部署示例

**对比**:
| 特性 | stdio 模式 | HTTP 模式 |
|------|-----------|-----------|
| 协议 | stdin/stdout | HTTP REST |
| 适用场景 | 本地调用 | 远程调用、Web 集成 |
| 并发 | 单线程 | 多线程并发 |
| 调试 | 需要管道工具 | 浏览器/curl |

### 🐛 Bug 修复

#### 修复序列化错误 "number out of range"

**问题描述**:
- 调用 `get_token_price` 工具时出现 `Serialization error: number out of range` 错误
- 错误发生在序列化 `PriceResult` 时

**根本原因**:
- `round_id` 字段类型为 `u128`
- Chainlink 返回的 round_id 值可能超过 JavaScript Number 的安全范围（2^53-1）
- `serde_json` 无法将超出范围的整数序列化为 JSON Number

**修复方案**:
- 将 `PriceResult.round_id` 序列化为 JSON 字符串
- 添加自定义序列化函数 `serialize_u128_as_string`
- 使用 `#[serde(serialize_with = "...")]` 属性

**影响**:
- ✅ `get_token_price` 工具现在可以正常返回结果
- ⚠️ API 变更：`round_id` 从 JSON Number 改为 JSON String
- 📝 客户端需要相应调整（详见 BUGFIX_SERIALIZATION.md）

**示例输出**:
```json
{
  "token": "ETH",
  "usd_price": 2450.75,
  "round_id": "18446744073709551615",
  "decimals": 8,
  "updated_at": "2025-10-22T07:00:00Z",
  "is_stale": false
}
```

**测试**:
- ✅ 新增测试 `test_price_result_serialization_with_large_round_id`
- ✅ 所有测试通过 (24 passed, 1 ignored)

**相关文件**:
- `src/services/price.rs` - 添加序列化函数
- `BUGFIX_SERIALIZATION.md` - 详细修复文档

---

## [0.1.0] - 2025-10-22

### ✨ 新功能

#### MCP 工具实现
- ✅ `get_balance` - 查询 ETH 和 ERC20 代币余额
- ✅ `get_token_price` - 从 Chainlink 获取代币价格
- ✅ `swap_tokens` - Uniswap V2 交换模拟

#### 技术栈
- ✅ Tokio 异步运行时
- ✅ ethers-rs Ethereum 客户端
- ✅ Moka 异步缓存（可升级 Redis）
- ✅ Chainlink 价格预言机集成
- ✅ Uniswap V2 Router 集成
- ✅ JSON-RPC 2.0 协议实现
- ✅ tracing 结构化日志

#### 架构设计
- ✅ 分层架构（Protocol → Service → Provider → Infrastructure）
- ✅ 完整的异步 I/O
- ✅ 并发 RPC 调用优化
- ✅ 缓存策略（60s TTL）
- ✅ 完善的错误处理

#### 文档
- ✅ README.md - 完整使用文档
- ✅ QUICKSTART.md - 快速上手指南
- ✅ IMPLEMENTATION_SUMMARY.md - 实施总结
- ✅ BUILD_STATUS.md - 构建状态

#### 测试
- ✅ 16 个单元测试
- ✅ 7 个集成测试
- ✅ 100% 测试通过率

### 🔒 安全性
- ✅ 输入验证（地址、金额、滑点）
- ✅ 交易仅模拟，不上链
- ✅ 私钥环境变量配置

### 📚 已知限制
- 仅支持 Ethereum Mainnet
- Uniswap V2 only
- Moka 单实例缓存
- 无内置速率限制

---

## 版本说明

### 语义化版本
- **MAJOR**: 不兼容的 API 变更
- **MINOR**: 向后兼容的新功能
- **PATCH**: 向后兼容的 Bug 修复

### 发布周期
- Bug 修复：按需发布
- 新功能：按计划发布
- 重大更新：提前公告

---

最后更新: 2025-10-22
