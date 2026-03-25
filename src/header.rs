use crate::answer;
use anyhow::Result;

pub struct Header {
    pub packet_identifier: u16,       // 16 bits
    pub query_response_indicator: u8, // 1 bit
    pub operation_code: u8,           // 4 bits
    pub authoritative_answer: u8,     // 1 bit
    pub truncation: u8,               // 1 bit
    pub recursion_desired: u8,        // 1 bit
    pub recursion_available: u8,      // 1 bit
    pub reserved: u8,                 // 3 bits
    pub response_code: u8,            // 4 bits
    pub question_count: u16,          // 16 bits
    pub answer_record_count: u16,     // 16 bits
    pub authority_record_count: u16,  // 16 bits
    pub additional_record_count: u16, // 16 bits
}

pub fn parse_header(query: &[u8]) -> Result<(Header, usize)> {
    if query.len() < 12 {
        anyhow::bail!("Query is too short to contain a valid DNS header");
    }

    let packet_identifier = u16::from_be_bytes([query[0], query[1]]);

    // Flags are stored in the next 2 bytes (16 bits)
    let flags = u16::from_be_bytes([query[2], query[3]]);
    let query_response_indicator = ((flags >> 15) & 0x1) as u8;
    let operation_code = ((flags >> 11) & 0xF) as u8;
    let authoritative_answer = ((flags >> 10) & 0x1) as u8;
    let truncation = ((flags >> 9) & 0x1) as u8;
    let recursion_desired = ((flags >> 8) & 0x1) as u8;
    let recursion_available = ((flags >> 7) & 0x1) as u8;
    let reserved = ((flags >> 4) & 0x7) as u8;
    let response_code = (flags & 0xF) as u8;

    let question_count = u16::from_be_bytes([query[4], query[5]]);
    let answer_record_count = u16::from_be_bytes([query[6], query[7]]);
    let authority_record_count = u16::from_be_bytes([query[8], query[9]]);
    let additional_record_count = u16::from_be_bytes([query[10], query[11]]);

    Ok((
        Header {
            packet_identifier,
            query_response_indicator,
            operation_code,
            authoritative_answer,
            truncation,
            recursion_desired,
            recursion_available,
            reserved,
            response_code,
            question_count,
            answer_record_count,
            authority_record_count,
            additional_record_count,
        },
        12,
    ))
}

pub const fn response_header(query_header: &Header, response_answers: &[answer::Answer]) -> Header {
    Header {
        packet_identifier: query_header.packet_identifier,
        query_response_indicator: 1, // This is a response
        operation_code: query_header.operation_code,
        authoritative_answer: 0,
        truncation: 0,
        recursion_desired: query_header.recursion_desired,
        recursion_available: 0,
        reserved: 0,
        response_code: if query_header.operation_code == 0 {
            0
        } else {
            4
        }, // No error for standard queries, Not Implemented for others
        question_count: query_header.question_count,
        // #[allow(clippy::cast_possible_truncation)]
        answer_record_count: response_answers.len() as u16, // Number of answers
        authority_record_count: 0,                          // No authority records
        additional_record_count: 0,                         // No additional records
    }
}

pub fn encode_header(header: &Header) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(12);

    bytes.extend_from_slice(&header.packet_identifier.to_be_bytes());

    // Construct the flags field by combining the individual components
    let flags = (u16::from(header.query_response_indicator) << 15)
        | (u16::from(header.operation_code) << 11)
        | (u16::from(header.authoritative_answer) << 10)
        | (u16::from(header.truncation) << 9)
        | (u16::from(header.recursion_desired) << 8)
        | (u16::from(header.recursion_available) << 7)
        | (u16::from(header.reserved) << 4)
        | (u16::from(header.response_code));
    bytes.extend_from_slice(&flags.to_be_bytes());

    bytes.extend_from_slice(&header.question_count.to_be_bytes());
    bytes.extend_from_slice(&header.answer_record_count.to_be_bytes());
    bytes.extend_from_slice(&header.authority_record_count.to_be_bytes());
    bytes.extend_from_slice(&header.additional_record_count.to_be_bytes());
    bytes
}
