use anyhow::Result;

pub fn parse_name(query: &[u8], mut offset: usize) -> Result<(String, usize)> {
    let mut name = String::new();
    let mut pos = offset;
    let mut jumped = false;

    loop {
        if pos >= query.len() {
            anyhow::bail!("Query is too short to contain a valid name");
        }
        let length = query[pos] as usize;
        pos += 1;

        if length == 0 {
            if !jumped {
                offset = pos;
            }
            break;
        }

        if (length & 0xC0) == 0xC0 {
            if !jumped {
                offset = pos + 1;
                jumped = true;
            }
            if pos + 1 >= query.len() {
                anyhow::bail!("Query is too short to contain a valid pointer");
            }
            pos = (length & 0x3F) << 8 | (query[pos] as usize);
            if pos >= query.len() {
                anyhow::bail!("Query is too short to contain a valid pointer target");
            }
            continue;
        }

        if pos + length > query.len() {
            anyhow::bail!("Query is too short to contain a valid label");
        }

        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&String::from_utf8_lossy(&query[pos..pos + length]));
        pos += length;
    }

    Ok((name, offset))
}

pub fn encode_name(name: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for label in name.split('.') {
        #[allow(clippy::cast_possible_truncation)]
        bytes.push(label.len() as u8);
        bytes.extend_from_slice(label.as_bytes());
    }
    bytes.push(0); // Null byte to terminate the name
    bytes
}
