mod answer;
mod header;
mod question;

use std::io::Read;
use std::net::UdpSocket;

use crate::answer::Answer;
use crate::header::Header;
use crate::question::Question;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);

                let mut cursor = std::io::Cursor::new(&mut buf[..]);
                let recv_header = Header::parse(&mut cursor).expect("expects valid header");

                let mut questions = Vec::new();
                for _ in 0..recv_header.question_count {
                    let recv = Question::parse(&mut cursor).expect("expects valid question");
                    let q = Question::build(recv);
                    questions.push(q);
                }

                let mut header = Header::build(recv_header);

                header.flags.set_qr(true);
                header.set_question_count(questions.len() as u16);
                header.set_answer_record_count(questions.len() as u16);

                let mut response = Vec::new();
                response.extend_from_slice(&header.to_bytes());

                let mut answers = Vec::new();
                for q in questions {
                    answers.push(Answer::build(&q));
                    response.extend_from_slice(&q.to_bytes());
                }

                for a in answers {
                    response.extend_from_slice(&a.to_bytes());
                }

                udp_socket
                    .send_to(&response, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}

fn read_u16_be(cursor: &mut std::io::Cursor<&mut [u8]>) -> std::io::Result<u16> {
    let mut buf = [0u8; 2];
    cursor.read_exact(&mut buf)?;

    Ok(u16::from_be_bytes(buf))
}

fn read_u8(cursor: &mut std::io::Cursor<&mut [u8]>) -> std::io::Result<u8> {
    let mut buf = [0u8; 1];
    cursor.read_exact(&mut buf)?;

    Ok(buf[0])
}
