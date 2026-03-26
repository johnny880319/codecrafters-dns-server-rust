use anyhow::Result;

#[derive(Debug, Clone)]
pub struct Question {
    pub name: String,
    pub kind: u16,
    pub class: u16,
}

pub fn parse_question(
    query: &[u8],
    mut offset: usize,
    question_count: u16,
) -> Result<(Vec<Question>, usize)> {
    let mut questions = Vec::new();

    for _ in 0..question_count {
        let name;
        (name, offset) = parse_name(query, offset)?;

        if query.len() < offset + 4 {
            anyhow::bail!("Query is too short to contain a valid question");
        }

        let kind = u16::from_be_bytes([query[offset], query[offset + 1]]);
        let class = u16::from_be_bytes([query[offset + 2], query[offset + 3]]);
        offset += 4;

        questions.push(Question { name, kind, class });
    }

    Ok((questions, offset))
}

pub fn encode_question(questions: &[Question]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for question in questions {
        for label in question.name.split('.') {
            // #[allow(clippy::cast_possible_truncation)]
            // 123
            bytes.push(label.len() as u8);
            bytes.extend_from_slice(label.as_bytes());
        }
        bytes.push(0); // Null byte to terminate the name
        bytes.extend_from_slice(&question.kind.to_be_bytes());
        bytes.extend_from_slice(&question.class.to_be_bytes());
    }
    bytes
}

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
// test
