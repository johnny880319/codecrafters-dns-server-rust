use anyhow::Result;

pub struct Answer {
    pub name: String,
    pub kind: u16,
    pub class: u16,
    pub ttl: u32,
    pub data_length: u16,
    pub data: Vec<u8>,
}

pub fn parse_answer(
    query: &[u8],
    mut offset: usize,
    answer_count: u16,
) -> Result<(Vec<Answer>, usize)> {
    return Ok((Vec::new(), offset));
}

pub fn response_answer(answers: &[Answer]) -> Vec<Answer> {
    answers.to_vec()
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
        bytes.extend_from_slice(&answer.data_length.to_be_bytes());
        bytes.extend_from_slice(&answer.data);
    }
    bytes
}
