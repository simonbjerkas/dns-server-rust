use std::io::{Cursor, Read};

use super::{read_u8, read_u16_be};

pub struct Question {
    pub qname: Vec<u8>,
    qtype: u16,
    qrecord: u16,
}

impl Default for Question {
    fn default() -> Self {
        Question {
            qname: encode_name("codecrafters.io"),
            qtype: 1,
            qrecord: 1,
        }
    }
}

impl Question {
    pub fn build(question: Question) -> Question {
        Question {
            qname: question.qname,
            qtype: 1,
            qrecord: 1,
        }
    }

    pub fn parse(cursor: &mut Cursor<&mut [u8]>) -> std::io::Result<Question> {
        let mut qname = Vec::new();

        loop {
            let byte = read_u8(cursor)?;
            if byte == b'\0' {
                qname.push(byte);
                break;
            }

            if byte & 0xC0 == 0xC0 {
                let next_byte = read_u8(cursor)?;
                let offset = ((byte & 0x3F) as u16) << 8 | next_byte as u16;
                let pos = cursor.position();
                cursor.set_position(offset as u64);
                loop {
                    let byte = read_u8(cursor)?;
                    if byte == b'\0' {
                        qname.push(byte);
                        break;
                    }
                    read_label(cursor, byte, &mut qname)?;
                }
                cursor.set_position(pos);
                break;
            } else {
                read_label(cursor, byte, &mut qname)?;
            }
        }

        let qtype = read_u16_be(cursor)?;
        let qrecord = read_u16_be(cursor)?;

        Ok(Question {
            qname,
            qtype,
            qrecord,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();

        buf.extend_from_slice(&self.qname);
        buf.extend_from_slice(&self.qtype.to_be_bytes());
        buf.extend_from_slice(&self.qrecord.to_be_bytes());

        buf
    }
}

pub fn encode_name(name: &str) -> Vec<u8> {
    let mut out = Vec::new();

    for label in name.split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }

    out.push(0);
    out
}

fn read_label(
    cursor: &mut Cursor<&mut [u8]>,
    byte: u8,
    qname: &mut Vec<u8>,
) -> std::io::Result<()> {
    let mut buf = vec![0u8; byte as usize];
    cursor.read_exact(&mut buf)?;
    qname.push(byte);
    qname.extend_from_slice(&buf);
    Ok(())
}
