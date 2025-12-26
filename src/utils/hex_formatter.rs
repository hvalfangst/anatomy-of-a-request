pub fn format_hex_view(data: &[u8]) -> String {
    let mut result = String::new();

    for (i, chunk) in data.chunks(16).enumerate() {
        // Address
        result.push_str(&format!("{:08x}  ", i * 16));

        // Hex bytes
        for (j, byte) in chunk.iter().enumerate() {
            result.push_str(&format!("{:02x} ", byte));
            if j == 7 {
                result.push(' ');
            }
        }

        // Padding if last line is incomplete
        if chunk.len() < 16 {
            for j in chunk.len()..16 {
                result.push_str("   ");
                if j == 7 {
                    result.push(' ');
                }
            }
        }

        // ASCII representation
        result.push_str(" |");
        for byte in chunk {
            if *byte >= 32 && *byte <= 126 {
                result.push(*byte as char);
            } else {
                result.push('.');
            }
        }
        result.push_str("|\n");
    }

    result
}

pub fn format_ascii_view(data: &[u8]) -> String {
    let mut result = String::new();

    for byte in data {
        if *byte >= 32 && *byte <= 126 {
            result.push(*byte as char);
        } else if *byte == b'\n' {
            result.push('\n');
        } else if *byte == b'\r' {
            // Skip carriage returns
        } else if *byte == b'\t' {
            result.push('\t');
        } else {
            result.push_str(&format!("[{:02x}]", byte));
        }
    }

    result
}

pub fn format_hex_bytes(data: &[u8], max_bytes: usize) -> String {
    let limited_data = if data.len() > max_bytes {
        &data[..max_bytes]
    } else {
        data
    };

    let hex_string: Vec<String> = limited_data
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();

    let mut result = hex_string.join(" ");

    if data.len() > max_bytes {
        result.push_str(&format!(" ... ({} more bytes)", data.len() - max_bytes));
    }

    result
}
