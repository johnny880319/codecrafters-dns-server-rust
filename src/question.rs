use crate::utility;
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
        (name, offset) = utility::parse_name(query, offset)?;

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
