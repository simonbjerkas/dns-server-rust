use std::io::{Cursor, Read, Write};

pub struct Header {
    id: u16,
    pub flags: Flags,
    question_count: u16,
    answer_record_count: u16,
    authority_record_count: u16,
    additional_record_count: u16,
}

#[derive(Debug, Default)]
pub struct Flags(u16);

#[allow(dead_code)]
impl Flags {
    fn to_be_bytes(&self) -> [u8; 2] {
        self.0.to_be_bytes()
    }

    /// Set the query or response.
    ///
    /// If val is true, set to response. If val is false, set to query
    pub fn set_qr(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 15;
        } else {
            self.0 &= !(1 << 15);
        }
    }

    /// Get the Query Response value.
    ///
    /// false represent query, true represent response
    fn qr(&self) -> bool {
        (self.0 >> 15) & 1 == 1
    }

    /// Set opcode (4 bits)
    fn set_opcode(&mut self, val: u8) {
        let val = (val & 0b1111) as u16;
        self.0 &= !(0b1111 << 11);
        self.0 |= val << 11;
    }

    /// Get opcode (4 bits)
    fn opcode(&self) -> u8 {
        ((self.0 >> 11) & 0b1111) as u8
    }

    /// Set the Authoritative Answer
    ///
    /// If val is true, the responding server "owns" the domain, i.e. is authoritative.
    /// If false, the server don't.
    fn set_aa(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 10;
        } else {
            self.0 &= !(1 << 10);
        }
    }

    /// Get the Authoritative Answer
    ///
    /// If true, the server owns the domain
    fn aa(&self) -> bool {
        (self.0 >> 10) & 1 == 1
    }

    /// Set Truncation
    ///
    /// val should be true if message is larger than 512 bytes.
    /// is always false in UDP responses
    fn set_tc(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 9;
        } else {
            self.0 &= !(1 << 9);
        }
    }

    /// Get the Truncation value
    ///
    /// true if message is over 512 bytes
    fn tc(&self) -> bool {
        (self.0 >> 9) & 1 == 1
    }

    /// Set Recursion Desired
    ///
    /// val is true if the server should recursively resolve the query
    fn set_rd(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 8;
        } else {
            self.0 &= !(1 << 8);
        }
    }

    /// Get the Recursion Desired value
    ///
    /// is true if server should resolve query recursively
    fn rd(&self) -> bool {
        (self.0 >> 8) & 1 == 1
    }

    /// Set Recursion Available
    ///
    /// Server sets to true if recursion is available
    fn set_ra(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 7;
        } else {
            self.0 &= !(1 << 7);
        }
    }

    /// Get the Recursion Available value
    fn ra(&self) -> bool {
        (self.0 >> 7) & 1 == 1
    }

    /// Set Reserved / Z (3 bits)
    ///
    /// Historically reserved; must usually be 0.
    fn set_z(&mut self, val: u8) {
        let val = (val & 0b111) as u16;
        self.0 &= !(0b111 << 4);
        self.0 |= val << 4;
    }

    /// Get Reserved / Z (3 bits)
    fn z(&self) -> u8 {
        ((self.0 >> 4) & 0b111) as u8
    }

    /// Set Response Code (4 bits)
    fn set_rcode(&mut self, val: u8) {
        let val = (val & 0b1111) as u16;
        self.0 &= !0b1111;
        self.0 |= val;
    }

    /// Get the Response Code value
    fn rcode(&self) -> u8 {
        (self.0 & 0b1111) as u8
    }
}

impl Default for Header {
    fn default() -> Self {
        Header {
            id: 1234,
            flags: Flags::default(),
            question_count: 0,
            answer_record_count: 0,
            authority_record_count: 0,
            additional_record_count: 0,
        }
    }
}

impl Header {
    pub fn build(header: Header) -> Header {
        let mut flags = header.flags;
        flags.set_qr(true);
        flags.set_aa(false);
        flags.set_tc(false);
        flags.set_ra(false);
        flags.set_z(0);
        if flags.opcode() != 0 {
            flags.set_rcode(4);
        }

        println!("{flags:?}");

        Header {
            id: header.id,
            flags,
            question_count: 0,
            answer_record_count: 0,
            authority_record_count: 0,
            additional_record_count: 0,
        }
    }

    pub fn parse(mut cursor: Cursor<&mut [u8]>) -> std::io::Result<Header> {
        let id = read_u16_be(&mut cursor)?;
        let flags = Flags(read_u16_be(&mut cursor)?);
        let question_count = read_u16_be(&mut cursor)?;
        let answer_record_count = read_u16_be(&mut cursor)?;
        let authority_record_count = read_u16_be(&mut cursor)?;
        let additional_record_count = read_u16_be(&mut cursor)?;

        Ok(Header {
            id,
            flags,
            question_count,
            answer_record_count,
            authority_record_count,
            additional_record_count,
        })
    }

    pub fn to_bytes(&self) -> [u8; 12] {
        let mut buf = [0u8; 12];
        let mut cursor = Cursor::new(&mut buf[..]);

        cursor.write_all(&self.id.to_be_bytes()).unwrap();
        cursor.write_all(&self.flags.to_be_bytes()).unwrap();
        cursor
            .write_all(&self.question_count.to_be_bytes())
            .unwrap();
        cursor
            .write_all(&self.answer_record_count.to_be_bytes())
            .unwrap();
        cursor
            .write_all(&self.authority_record_count.to_be_bytes())
            .unwrap();
        cursor
            .write_all(&self.additional_record_count.to_be_bytes())
            .unwrap();

        buf
    }

    pub fn set_question_count(&mut self, count: u16) {
        self.question_count = count;
    }

    pub fn set_answer_record_count(&mut self, count: u16) {
        self.answer_record_count = count;
    }
}

fn read_u16_be(cursor: &mut Cursor<&mut [u8]>) -> std::io::Result<u16> {
    let mut bytes = [0u8; 2];
    cursor.read_exact(&mut bytes)?;

    Ok(u16::from_be_bytes(bytes))
}
