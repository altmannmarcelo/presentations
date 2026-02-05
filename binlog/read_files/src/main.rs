use std::io::{self, Read};
use std::convert::TryInto;
use std::process;

fn hex_to_bytes(hex: &str) -> Result<[u8; 19], String> {
    let mut buf = [0u8; 19];
    let cleaned: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() < 38 {
        return Err(format!("Insufficient hex data: expected 38 chars, got {}", cleaned.len()));
    }
    for i in 0..19 {
        let byte_str = &cleaned[2 * i..2 * i + 2];
        buf[i] = u8::from_str_radix(byte_str, 16)
            .map_err(|e| format!("Failed to parse hex at {}: {}", byte_str, e))?;
    }
    Ok(buf)
}

fn main() {
    // Read hex string from stdin
    let mut hex_input = String::new();
    if io::stdin().read_to_string(&mut hex_input).is_err() {
        eprintln!("Error reading stdin");
        process::exit(1);
    }

    // Convert hex to byte buffer
    let buf = match hex_to_bytes(&hex_input) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("{}", err);
            process::exit(1);
        }
    };

    // Parse fields (little-endian)
    let timestamp = u32::from_le_bytes(buf[0..4].try_into().unwrap());
    let event_type = buf[4];
    let server_id = u32::from_le_bytes(buf[5..9].try_into().unwrap());
    let event_size = u32::from_le_bytes(buf[9..13].try_into().unwrap());
    let next_pos = u32::from_le_bytes(buf[13..17].try_into().unwrap());
    let flags = u16::from_le_bytes(buf[17..19].try_into().unwrap());

    // Print results
    println!("Binlog Event Common Header (parsed from hex):");
    println!("  Timestamp     : {} (seconds since Unix epoch)", timestamp);
    println!("  Event Type    : {:#x}", event_type);
    println!("  Server ID     : {}", server_id);
    println!("  Event Size    : {} bytes", event_size);
    println!("  Next Position : {}", next_pos);
    println!("  Flags         : 0x{:04x}", flags);
}
