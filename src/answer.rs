use crate::question::Question;

pub struct Answer {
    pub name: String,
    pub kind: u16,
    pub class: u16,
    pub ttl: u32,
    pub length: u16,
    pub data: Vec<u8>,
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
            // #[allow(clippy::cast_possible_truncation)]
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
