# calldata-generator

A command-line tool for generating ABI-encoded calldata for Ethereum smart contract function calls. Built with Rust using the [Alloy](https://github.com/alloy-rs/alloy) library.

## Why?

When interacting with smart contracts, you need properly ABI-encoded calldata. This tool makes it easy to generate that calldata from a function signature and arguments, which is useful for:

- Testing smart contract calls
- Building transactions programmatically
- Debugging contract interactions

## Basic Usage

calldata-generator <function-signature> <arg1> <arg2>

### Examples

**Simple token transfer:**
calldata-generator "transfer(address,uint256)" \
 "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb" \
 "100"

**Using full Solidity syntax:**
calldata-generator "function transfer(address to, uint256 amount) external" \
 "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb" \
 "100"

**Boolean values:**
calldata-generator "setValue(bool)" "true"

**Hex numbers:**
calldata-generator "setValue(uint256)" "0xff"

**Bytes:**
calldata-generator "setData(bytes)" "0xdeadbeef"

**Fixed bytes:**
calldata-generator "setHash(bytes32)" \
 "0x0000000000000000000000000000000000000000000000000000000000000001"

**Arrays:**
calldata-generator "setValues(uint256[])" "1,2,3,4,5"

**Multiple arguments:**
calldata-generator "approve(address,uint256)" \
 "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb" \
 "1000000000000000000"

## Supported Types

- **Primitives**: `address`, `bool`, `string`
- **Integers**: `uint8`...`uint256`, `int8`...`int256`
- **Bytes**: `bytes` (dynamic), `bytes1`...`bytes32` (fixed)
- **Arrays**: `T[]` (dynamic), `T[N]` (fixed-size)
- **Tuples**: `(T1,T2,...)`

## Input Formats

- **Addresses**: `0x` prefixed hex (checksummed or not)
- **Booleans**: `true`, `false`, `1`, `0`
- **Numbers**: Decimal (`100`) or hex (`0x64`)
- **Bytes**: `0x` prefixed hex
- **Arrays/Tuples**: Comma-separated values (`1,2,3`)
