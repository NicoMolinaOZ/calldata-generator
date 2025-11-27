use alloy::{
    dyn_abi::{DynSolType, DynSolValue, JsonAbiExt},
    hex,
    json_abi::Function,
    primitives::{Address, Bytes as ABytes, I256, U256},
};
use clap::Parser;
use std::{error::Error, str::FromStr};

/// Simple calldata generator using Alloy dyn_abi
#[derive(Parser, Debug)]
#[command(name = "calldata-gen-alloy")]
#[command(about = "Generate ABI-encoded calldata (Alloy) from a function signature + args")]
struct Cli {
    /// Function signature.
    ///
    /// Examples:
    ///   "transfer(address,uint256)"
    ///   "function transfer(address to, uint256 amount) external"
    signature: String,

    /// Arguments (as strings) in order, e.g. "0x1234... 42 true"
    args: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let calldata = encode_calldata(&cli.signature, &cli.args)?;
    println!("{calldata}");

    Ok(())
}

/// Encode calldata given a function signature and argument strings
fn encode_calldata(signature: &str, args: &[String]) -> Result<String, Box<dyn Error>> {
    let sig = signature.trim();

    // Accept both:
    // - full Solidity fn: "function foo(uint a) external"
    // - short form:       "foo(uint256,address)"
    let full_sig = if sig.starts_with("function ") {
        sig.to_owned()
    } else {
        format!("function {} external", sig)
    };

    // Parse the function signature into a json_abi::Function
    let func = Function::parse(&full_sig)?;

    if func.inputs.len() != args.len() {
        return Err(format!(
            "Argument count mismatch: function expects {}, got {}",
            func.inputs.len(),
            args.len()
        )
        .into());
    }

    // Convert each CLI arg string into a DynSolValue based on its ABI type
    let mut values = Vec::with_capacity(args.len());
    for (param, arg) in func.inputs.iter().zip(args) {
        let v = parse_arg(&param.ty, arg)?;
        values.push(v);
    }

    // Encode selector + arguments
    let bytes = func.abi_encode_input(&values)?;
    Ok(format!("0x{}", hex::encode(bytes)))
}

/// Parse a single arg string into a DynSolValue based on its Solidity type string
fn parse_arg(type_str: &str, value: &str) -> Result<DynSolValue, Box<dyn Error>> {
    // Let Alloy parse the Solidity type, e.g. "uint256[]", "address", "bytes32"
    let ty: DynSolType = type_str.parse()?;
    parse_value(&ty, value)
}

/// Core conversion from (DynSolType, string) -> DynSolValue
fn parse_value(ty: &DynSolType, value: &str) -> Result<DynSolValue, Box<dyn Error>> {
    match ty {
        DynSolType::Address => {
            let addr = Address::from_str(value)?;
            Ok(DynSolValue::Address(addr))
        }
        DynSolType::Bool => {
            let v = match value.to_lowercase().as_str() {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => return Err(format!("Invalid bool: {value}").into()),
            };
            Ok(DynSolValue::Bool(v))
        }
        DynSolType::Uint(bits) => {
            let n = parse_u256(value)?;
            Ok(DynSolValue::Uint(n, *bits))
        }
        DynSolType::Int(bits) => {
            let n = parse_i256(value)?;
            Ok(DynSolValue::Int(n, *bits))
        }
        DynSolType::String => Ok(DynSolValue::String(value.to_owned())),
        DynSolType::Bytes => {
            let raw = parse_hex_bytes(value)?;
            let bytes = ABytes::from(raw);
            Ok(DynSolValue::Bytes(bytes.into()))
        }
        DynSolType::FixedBytes(n) => {
            let raw = parse_hex_bytes(value)?;
            if raw.len() != *n {
                return Err(format!(
                    "Fixed bytes length mismatch: expected {n}, got {}",
                    raw.len()
                )
                .into());
            }
            // Convert Vec<u8> to FixedBytes<32> (Word) and pass size
            let mut word = [0u8; 32];
            word[..raw.len()].copy_from_slice(&raw);
            Ok(DynSolValue::FixedBytes(word.into(), *n))
        }
        DynSolType::Array(inner) => {
            // comma-separated: "1,2,3" / "0xabc...,0xdef..."
            let parts = split_list(value);
            let mut vals = Vec::with_capacity(parts.len());
            for p in parts {
                vals.push(parse_value(inner, p)?);
            }
            Ok(DynSolValue::Array(vals))
        }
        DynSolType::FixedArray(inner, len) => {
            let parts = split_list(value);
            if parts.len() != *len {
                return Err(format!(
                    "Fixed array length mismatch: expected {len}, got {}",
                    parts.len()
                )
                .into());
            }
            let mut vals = Vec::with_capacity(*len);
            for p in parts {
                vals.push(parse_value(inner, p)?);
            }
            Ok(DynSolValue::FixedArray(vals))
        }
        DynSolType::Tuple(inner) => {
            // extremely simple: "a,b,c" -> tuple elements
            let parts = split_list(value);
            if parts.len() != inner.len() {
                return Err(format!(
                    "Tuple arity mismatch: expected {}, got {}",
                    inner.len(),
                    parts.len()
                )
                .into());
            }
            let mut vals = Vec::with_capacity(inner.len());
            for (sub_ty, p) in inner.iter().zip(parts.into_iter()) {
                vals.push(parse_value(sub_ty, p)?);
            }
            Ok(DynSolValue::Tuple(vals))
        }
        // very niche cases (functions, etc.) can be added here if you need them
        other => Err(format!("Unsupported Solidity type in CLI helper: {other:?}").into()),
    }
}

fn parse_u256(s: &str) -> Result<U256, Box<dyn Error>> {
    if let Some(stripped) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Ok(U256::from_str_radix(stripped, 16)?)
    } else {
        Ok(U256::from_str(s)?)
    }
}

fn parse_i256(s: &str) -> Result<I256, Box<dyn Error>> {
    if let Some(stripped) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        // Parse hex as U256 first, then reinterpret as I256
        let unsigned = U256::from_str_radix(stripped, 16)?;
        Ok(I256::from_raw(unsigned))
    } else {
        Ok(I256::from_str(s)?)
    }
}

fn parse_hex_bytes(s: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let stripped = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    Ok(hex::decode(stripped)?)
}

fn split_list(s: &str) -> Vec<&str> {
    s.split(',')
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect()
}
