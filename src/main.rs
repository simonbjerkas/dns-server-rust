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
                let mut header = Header::build(recv_header);

                header.flags.set_qr(true);
                header.set_question_count(1);
                header.set_answer_record_count(1);

                let recv_question = Question::parse(&mut cursor).expect("expects valid question");
                let question = Question::build(recv_question);

                let answer = Answer::build(&question);

                let mut response = Vec::new();
                response.extend_from_slice(&header.to_bytes());
                response.extend_from_slice(&question.to_bytes());
                response.extend_from_slice(&answer.to_bytes());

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
    let mut bytes = [0u8; 2];
    cursor.read_exact(&mut bytes)?;

    Ok(u16::from_be_bytes(bytes))
}
