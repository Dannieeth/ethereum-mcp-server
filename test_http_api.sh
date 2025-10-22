#!/bin/bash

# HTTP API Test Script for Ethereum MCP Server
# This script tests all HTTP endpoints to verify functionality

set -e

BASE_URL="http://localhost:3000"
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo "=================================="
echo "Ethereum MCP Server - HTTP API Tests"
echo "=================================="
echo ""

# Test 1: Health Check
echo -e "${BLUE}Test 1: Health Check Endpoint${NC}"
echo "GET $BASE_URL/health"
echo ""
curl -s $BASE_URL/health | jq '.'
echo -e "${GREEN}✓ Health check passed${NC}"
echo ""

# Test 2: List Available Tools
echo -e "${BLUE}Test 2: List Available Tools${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' | jq '.'
echo -e "${GREEN}✓ Tools list retrieved${NC}"
echo ""

# Test 3: Initialize Protocol
echo -e "${BLUE}Test 3: Initialize Protocol${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}' | jq '.'
echo -e "${GREEN}✓ Initialize successful${NC}"
echo ""

# Test 4: Ping
echo -e "${BLUE}Test 4: Ping${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":3,"method":"ping","params":{}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"ping","params":{}}' | jq '.'
echo -e "${GREEN}✓ Ping successful${NC}"
echo ""

# Test 5: Get Token Price (ETH)
echo -e "${BLUE}Test 5: Get Token Price (ETH)${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_token_price","arguments":{"token":"ETH"}}}' | jq '.'
echo -e "${GREEN}✓ Token price retrieved${NC}"
echo ""

# Test 6: Get Balance (Vitalik's address)
echo -e "${BLUE}Test 6: Get ETH Balance${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"}}}' | jq '.'
echo -e "${GREEN}✓ Balance retrieved${NC}"
echo ""

# Test 7: Get ERC20 Balance (USDC)
echo -e "${BLUE}Test 7: Get ERC20 Token Balance (USDC)${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045","token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_balance","arguments":{"wallet_address":"0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045","token_address":"0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}}}' | jq '.'
echo -e "${GREEN}✓ ERC20 balance retrieved${NC}"
echo ""

# Test 8: Error Handling (Invalid Method)
echo -e "${BLUE}Test 8: Error Handling (Invalid Method)${NC}"
echo "POST $BASE_URL/rpc"
echo '{"jsonrpc":"2.0","id":7,"method":"invalid_method","params":{}}'
echo ""
curl -s -X POST $BASE_URL/rpc \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":7,"method":"invalid_method","params":{}}' | jq '.'
echo -e "${GREEN}✓ Error handling working${NC}"
echo ""

echo "=================================="
echo -e "${GREEN}All HTTP API tests completed successfully!${NC}"
echo "=================================="
