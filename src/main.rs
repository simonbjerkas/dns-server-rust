mod answer;
mod header;
mod question;

use std::env;
use std::io::{Cursor, Read};
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use crate::answer::Answer;
use crate::header::Header;
use crate::question::Question;

fn main() {
    let args: Vec<String> = env::args().collect();
    let resolver = match args.as_slice() {
        [_prog, flag, value] if flag == "--resolver" => {
            value.rsplit_once(':').and_then(|(address, port)| {
                let port = port.parse::<u16>().ok()?;
                let socket = UdpSocket::bind("127.0.0.1:2054")
                    .expect("Failed to bind to forwarding address");
                socket.connect((address, port)).ok()?;
                socket.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
                Some(socket)
            })
        }
        _ => None,
    };

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        let (size, source) = match udp_socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                continue;
            }
        };

        println!("Received {} bytes from {}", size, source);

        if let Some(ref upstream) = resolver {
            handle_req(&udp_socket, &mut buf[..], source, |q| {
                let mut header = Header::default();
                header.set_question_count(1);

                let mut req = Vec::new();

                req.extend_from_slice(&header.to_bytes());
                req.extend_from_slice(&q.to_bytes());

                if upstream.send(&req).is_err() {
                    todo!();
                }

                let mut res = [0; 512];
                let len = match upstream.recv(&mut res) {
                    Ok(len) => len,
                    Err(_) => todo!(),
                };

                let mut cursor = Cursor::new(&mut res[..len]);
                cursor.set_position(12); // The length of the header
                let _quest = Question::parse(&mut cursor);

                match Answer::parse(&mut cursor) {
                    Ok(a) => a,
                    Err(_) => todo!(),
                }
            });
        } else {
            handle_req(&udp_socket, &mut buf[..], source, Answer::build);
        }
    }
}

fn read_u16_be(cursor: &mut std::io::Cursor<&mut [u8]>) -> std::io::Result<u16> {
    let mut buf = [0u8; 2];
    cursor.read_exact(&mut buf)?;

    Ok(u16::from_be_bytes(buf))
}

fn read_u32_be(cursor: &mut std::io::Cursor<&mut [u8]>) -> std::io::Result<u32> {
    let mut buf = [0u8; 4];
    cursor.read_exact(&mut buf)?;

    Ok(u32::from_be_bytes(buf))
}

fn read_u8(cursor: &mut std::io::Cursor<&mut [u8]>) -> std::io::Result<u8> {
    let mut buf = [0u8; 1];
    cursor.read_exact(&mut buf)?;

    Ok(buf[0])
}

fn handle_req<F>(server: &UdpSocket, packet: &mut [u8], client_addr: SocketAddr, compute_answer: F)
where
    F: Fn(&Question) -> Answer,
{
    let mut cursor = std::io::Cursor::new(&mut packet[..]);
    let recv_header = Header::parse(&mut cursor).expect("expects valid header");

    let mut questions = Vec::new();
    let mut answers = Vec::new();

    for _ in 0..recv_header.question_count {
        let recv = Question::parse(&mut cursor).expect("expects valid question");
        let q = Question::build(recv);
        let a = compute_answer(&q);
        questions.push(q.to_bytes());
        answers.push(a.to_bytes());
    }

    let mut header = Header::build(recv_header);

    header.flags.set_qr(true);
    header.set_question_count(questions.len() as u16);
    header.set_answer_record_count(questions.len() as u16);

    let mut response = Vec::new();
    response.extend_from_slice(&header.to_bytes());
    response.extend_from_slice(&questions.into_iter().flatten().collect::<Vec<u8>>());
    response.extend_from_slice(&answers.into_iter().flatten().collect::<Vec<u8>>());

    server
        .send_to(&response, client_addr)
        .expect("Failed to send response");
}
