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

    Ok((questions, offset))
}

fn parse_name(query: &[u8], offset: usize) -> Result<(String, usize)> {
    let mut name = String::new();
    let mut current_offset = offset;

    loop {
        if current_offset >= query.len() {
            anyhow::bail!("Query is too short to contain a valid name");
        }

        let length = query[current_offset] as usize;

        if length == 0 {
            current_offset += 1;
            break;
        }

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

    Ok((name, current_offset - offset))
}
