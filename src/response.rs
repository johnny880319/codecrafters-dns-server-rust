use crate::header;
use crate::question;
use anyhow::Result;

pub fn respond_to_query(query: &[u8]) -> Result<Vec<u8>> {
    let (query_header, offset) = header::parse_header(query)?;
    let (query_questions, _) =
        question::parse_question(query, offset, query_header.question_count)?;
    // let (query_answers, remaining) = answer::parse_answer(remaining, offset, query_header.answer_count)?;
    // let (query_authority, remaining) =
    //     authority::parse_authority(remaining, offset, query_header.authority_record_count)?;
    // let (query_additional, _) =
    //     additional::parse_additional(remaining, offset, query_header.additional_record_count)?;

    let response_header = header::response_header(&query_header);
    let response_questions = question::response_question(&query_questions);
    // let response_answers = answer::response_answer(&query_answers);
    // let response_authority = authority::response_authority(&query_authority);
    // let response_additional = additional::response_additional(&query_additional);

    let mut response_bytes = header::encode_header(&response_header);
    response_bytes.extend(question::encode_question(&response_questions));
    // response_bytes.extend(answer::encode_answer(&response_answers));
    // response_bytes.extend(authority::encode_authority(&response_authority));
    // response_bytes.extend(additional::encode_additional(&response_additional));
    Ok(response_bytes)
}
