mod answer;
mod header;
mod question;

use std::net::UdpSocket;

use crate::header::Header;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);

                let cursor = std::io::Cursor::new(&mut buf[..]);
                let recv_header = Header::parse(cursor).expect("expects valid header");
                let mut header = Header::build(recv_header);

                header.flags.set_qr(true);
                header.set_question_count(1);
                header.set_answer_record_count(1);

                let question = question::Question::default();

                let answer = answer::Answer::default();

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
