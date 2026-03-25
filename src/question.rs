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
) -> Result<(Vec<Question>, &[u8])> {
    let mut questions = Vec::new();

    for _ in 0..question_count {
        let (name, name_len) = parse_name(query, offset)?;
        offset += name_len;

        if query.len() < offset + 4 {
            anyhow::bail!("Query is too short to contain a valid question");
        }

        let kind = u16::from_be_bytes([query[offset], query[offset + 1]]);
        let class = u16::from_be_bytes([query[offset + 2], query[offset + 3]]);
        offset += 4;

        questions.push(Question { name, kind, class });
    }

    Ok((questions, &query[offset..]))
}

pub fn response_question(questions: &[Question]) -> Vec<Question> {
    questions.to_vec()
}

pub fn encode_question(questions: &[Question]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for question in questions {
        for label in question.name.split('.') {
            #[allow(clippy::cast_possible_truncation)]
            bytes.push(label.len() as u8);
            bytes.extend_from_slice(label.as_bytes());
        }
        bytes.push(0); // Null byte to terminate the name
        bytes.extend_from_slice(&question.kind.to_be_bytes());
        bytes.extend_from_slice(&question.class.to_be_bytes());
    }
    bytes
}

fn parse_name(query: &[u8], offset: usize) -> Result<(String, usize)> {
    let mut name = String::new();
    let mut current_offset = offset;
    let mut jumped = false;
    let mut jump_offset = 0;

    loop {
        if current_offset >= query.len() {
            anyhow::bail!("Query is too short to contain a valid name");
        }

        let length = query[current_offset] as usize;

        if length == 0 {
            current_offset += 1;
            break;
        }

        // Check for pointer (compression)
        if length & 0xC0 == 0xC0 {
            if current_offset + 1 >= query.len() {
                anyhow::bail!("Query is too short to contain a valid pointer");
            }
            let pointer = (length & 0x3F) << 8 | (query[current_offset + 1] as usize);
            if !jumped {
                jump_offset = current_offset + 2;
                jumped = true;
            }
            current_offset = pointer;
            continue;
        }

        current_offset += 1;

        if current_offset + length > query.len() {
            anyhow::bail!("Query is too short to contain a valid label");
        }

        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&String::from_utf8_lossy(
            &query[current_offset..current_offset + length],
        ));
        current_offset += length;
    }

    Ok((
        name,
        if jumped {
            jump_offset
        } else {
            current_offset - offset
        },
    ))
}
