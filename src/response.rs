use crate::header;
use anyhow::Result;

pub fn respond_to_query(query: &[u8]) -> Result<Vec<u8>> {
    let query_header = header::parse_header(query)?;
    let response_header = header::Header {
        packet_identifier: query_header.packet_identifier,
        query_response_indicator: 1, // This is a response
        operation_code: query_header.operation_code,
        authoritative_answer: 0,
        truncation: 0,
        recursion_desired: query_header.recursion_desired,
        recursion_available: 0,
        reserved: 0,
        response_code: 0, // No error
        question_count: query_header.question_count,
        answer_record_count: 0,     // No answers
        authority_record_count: 0,  // No authority records
        additional_record_count: 0, // No additional records
    };
    let response_bytes = header::encode_header(&response_header);
    Ok(response_bytes)
}
