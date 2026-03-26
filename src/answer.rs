use crate::question::Question;
use crate::utility;

pub struct Answer {
    pub name: String,
    pub kind: u16,
    pub class: u16,
    pub ttl: u32,
    pub length: u16,
    pub data: Vec<u8>,
}

pub fn parse_answer(
    query: &[u8],
    mut offset: usize,
    answer_record_count: u16,
) -> anyhow::Result<(Vec<Answer>, usize)> {
    let mut answers = Vec::new();

    for _ in 0..answer_record_count {
        let name;
        (name, offset) = utility::parse_name(query, offset)?;

        if query.len() < offset + 10 {
            anyhow::bail!("Query is too short to contain a valid answer");
        }

        let kind = u16::from_be_bytes([query[offset], query[offset + 1]]);
        let class = u16::from_be_bytes([query[offset + 2], query[offset + 3]]);
        let ttl = u32::from_be_bytes([
            query[offset + 4],
            query[offset + 5],
            query[offset + 6],
            query[offset + 7],
        ]);
        let length = u16::from_be_bytes([query[offset + 8], query[offset + 9]]);
        offset += 10;

        if query.len() < offset + length as usize {
            anyhow::bail!("Query is too short to contain the answer data");
        }

        let data = query[offset..offset + length as usize].to_vec();
        offset += length as usize;

        answers.push(Answer {
            name,
            kind,
            class,
            ttl,
            length,
            data,
        });
    }

    Ok((answers, offset))
}

pub fn response_answer(questions: &[Question]) -> Vec<Answer> {
    questions
        .iter()
        .map(|q| Answer {
            name: q.name.clone(),
            kind: q.kind,
            class: q.class,
            ttl: 3600,              // Example TTL, replace with actual value if needed
            length: 4,              // Example length, replace with actual value if needed
            data: vec![8, 8, 8, 8], // Example IP address, replace with actual value if needed
        })
        .collect()
}

pub fn encode_answer(answers: &[Answer]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for answer in answers {
        for label in answer.name.split('.') {
            #[allow(clippy::cast_possible_truncation)]
            bytes.push(label.len() as u8);
            bytes.extend_from_slice(label.as_bytes());
        }
        bytes.push(0); // Null byte to terminate the name
        bytes.extend_from_slice(&answer.kind.to_be_bytes());
        bytes.extend_from_slice(&answer.class.to_be_bytes());
        bytes.extend_from_slice(&answer.ttl.to_be_bytes());
        bytes.extend_from_slice(&answer.length.to_be_bytes());
        bytes.extend_from_slice(&answer.data);
    }
    bytes
}
