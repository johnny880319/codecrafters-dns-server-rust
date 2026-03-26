use crate::answer;
use crate::forwarding;
use crate::header;
use crate::question;
use anyhow::Result;

pub fn respond_to_query(query: &[u8], resolver_address: &str) -> Result<Vec<u8>> {
    let (query_header, offset_question) = header::parse_header(query)?;
    let (query_questions, offset_answer) =
        question::parse_question(query, offset_question, query_header.question_count)?;

    let response_answers = if resolver_address.is_empty() {
        answer::response_answer(&query_questions)
    } else {
        forwarding::get_answers_from_resolver(&query_header, &query_questions, resolver_address)?
    };
    let response_header = header::response_header(&query_header, &response_answers);

    let mut response_bytes = header::encode_header(&response_header);
    response_bytes.extend_from_slice(&query[offset_question..offset_answer]); // Copy the question section from the query
    response_bytes.extend(answer::encode_answer(&response_answers));
    Ok(response_bytes)
}
