# Bug 修复：序列化错误 "number out of range"

## 🐛 问题描述

### 错误信息
```
2025-10-22T07:02:46.601506Z ERROR ethereum_mcp_server::mcp::handler: src/mcp/handler.rs:61: Tool call error: Serialization error: number out of range
{"jsonrpc":"2.0","id":3,"result":{"content":[{"text":"Error: Serialization error: number out of range","type":"text"}],"is_error":true}}
```

### 触发条件
调用 `get_token_price` 工具时发生序列化错误。

## 🔍 根本原因

### 问题分析

**问题根源**: `u128` 类型超出 JSON Number 的安全范围

1. **JavaScript Number 限制**:
   - JavaScript Number 基于 IEEE 754 双精度浮点数
   - 最大安全整数: `2^53 - 1` = `9,007,199,254,740,991`
   - 约等于 9 千万亿

2. **u128 范围**:
   - 最小值: `0`
   - 最大值: `2^128 - 1` = `340,282,366,920,938,463,463,374,607,431,768,211,455`
   - 远超 JavaScript Number 的安全范围

3. **问题代码**:
```rust
// src/services/price.rs
pub struct PriceResult {
    // ...
    pub round_id: u128,  // ❌ 这里会导致序列化失败
    // ...
}
```

当 Chainlink 返回的 `round_id` 超过 JavaScript 安全整数范围时，`serde_json` 会报错 "number out of range"。

## ✅ 修复方案

### 解决方法：将大整数序列化为字符串

```rust
// src/services/price.rs

/// 价格查询结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceResult {
    // ...

    /// Chainlink轮次ID（序列化为字符串以避免JSON数字溢出）
    #[serde(serialize_with = "serialize_u128_as_string")]
    pub round_id: u128,

    // ...
}

/// 将 u128 序列化为字符串（避免 JSON 数字溢出）
fn serialize_u128_as_string<S>(value: &u128, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&value.to_string())
}
```

### 修复效果

**修复前**（JSON）:
```json
{
  "round_id": 18446744073709551615  // ❌ 超出范围，序列化失败
}
```

**修复后**（JSON）:
```json
{
  "round_id": "18446744073709551615"  // ✅ 字符串，安全传输
}
```

## 📊 影响范围

### 受影响的字段
- `PriceResult.round_id: u128` ✅ 已修复

### 其他类似字段检查
- ✅ `BalanceResult`: 使用 `String` 存储余额，无问题
- ✅ `SwapResult`: 使用 `String` 存储金额，无问题
- ✅ `PriceData` (内部类型): 不直接序列化，无问题

## 🧪 测试验证

### 新增测试
```rust
#[test]
fn test_price_result_serialization_with_large_round_id() {
    let result = PriceResult {
        token: "ETH".to_string(),
        usd_price: 2450.75,
        eth_price: None,
        decimals: 8,
        round_id: 18446744073709551615u128, // 接近 u64::MAX
        updated_at: chrono::Utc::now(),
        is_stale: false,
    };

    // 序列化应该成功
    let json = serde_json::to_string(&result).unwrap();

    // round_id 应该是字符串
    assert!(json.contains("\"round_id\":\"18446744073709551615\""));
}
```

### 测试结果
```bash
$ cargo test test_price_result_serialization_with_large_round_id
test result: ok. 1 passed; 0 failed
```

## 🔄 兼容性说明

### API 变更
- **字段类型**: `round_id` 从 JSON Number 变为 JSON String
- **影响**: 客户端需要将 `round_id` 作为字符串处理

### 迁移建议

**JavaScript/TypeScript 客户端**:
```typescript
// 修复前
const roundId: number = response.round_id;

// 修复后
const roundId: string = response.round_id;
// 如需数字，使用 BigInt
const roundIdBigInt: bigint = BigInt(response.round_id);
```

**Python 客户端**:
```python
# 修复前
round_id = response['round_id']  # int

# 修复后
round_id = response['round_id']  # str
# 如需整数
round_id_int = int(response['round_id'])
```

## 📚 相关资源

### JSON 数字范围问题
- [RFC 7159 - JSON 规范](https://tools.ietf.org/html/rfc7159)
- [MDN - Number.MAX_SAFE_INTEGER](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER)
- [Serde JSON - Number 类型限制](https://docs.serde.rs/serde_json/value/enum.Value.html#variant.Number)

### 类似问题的最佳实践
1. **大整数**: 序列化为字符串
2. **区块链地址**: 使用字符串（本项目已正确实现）
3. **余额/金额**: 使用字符串（本项目已正确实现）
4. **时间戳**: 使用 ISO 8601 字符串或 Unix 时间戳（秒）

## 🚀 部署说明

### 编译验证
```bash
# 编译成功
cargo build --release
    Finished `release` profile [optimized] target(s) in 3.68s

# 所有测试通过
cargo test
test result: ok. 24 passed; 0 failed; 1 ignored
```

### 重新部署步骤
1. 拉取最新代码
2. 重新编译：`cargo build --release`
3. 重启服务
4. 验证 `get_token_price` 工具正常工作

## 📝 总结

**问题**: u128 整数超出 JSON Number 安全范围
**影响**: `get_token_price` 工具调用失败
**修复**: 将 `round_id` 序列化为字符串
**状态**: ✅ 已修复并测试通过

---

**修复版本**: v0.1.1
**修复日期**: 2025-10-22
**测试状态**: 全部通过 (24/24)
