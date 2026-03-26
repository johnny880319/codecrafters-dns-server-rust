use crate::answer::Answer;
use crate::header::{self, Header};
use crate::question::{self, Question};
use anyhow::Result;
use std::net::UdpSocket;
use std::slice;

pub fn get_answers_from_resolver(
    query_header: &Header,
    query_questions: &[Question],
    resolver_address: &str,
) -> Result<Vec<Answer>> {
    let mut forwarded_header = query_header.clone();
    forwarded_header.question_count = 1; // Set question count to 1 for forwarding

    let resolve_socket =
        UdpSocket::bind("127.0.0.1:2054").expect("Failed to bind to resolver_address");
    let mut buf = [0; 512];

    let mut resolved_answers = Vec::new();
    for question in query_questions {
        let mut forwarded_bytes = header::encode_header(&forwarded_header);
        forwarded_bytes.extend(question::encode_question(slice::from_ref(question)));
        resolve_socket
            .send_to(&forwarded_bytes, resolver_address)
            .expect("Failed to send query to resolver");

        let (size, _) = resolve_socket.recv_from(&mut buf)?;
        let resolved_bytes = &buf[..size];
        let (resolved_header, offset_question) = header::parse_header(resolved_bytes)?;
        let (_, offset_answer) = question::parse_question(
            resolved_bytes,
            offset_question,
            resolved_header.question_count,
        )?;
        let (answers, _) = crate::answer::parse_answer(
            resolved_bytes,
            offset_answer,
            resolved_header.answer_record_count,
        )?;
        resolved_answers.extend(answers);
    }
    Ok(resolved_answers)
}
