use std::io::Write;

pub struct Header {
    id: u16,
    pub flags: Flags,
    question_count: u16,
    answer_record_count: u16,
    authority_record_count: u16,
    additional_record_count: u16,
}

#[derive(Default)]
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

    fn set_opcode(&mut self) {
        todo!()
    }
    fn opcode(&self) {
        todo!()
    }

    /// Set the Authoritative Answer
    ///
    /// If val is true, the responding server "owns" the domain, i.e. is authoritative.
    /// If false, the server don't.
    fn set_aa(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 11;
        } else {
            self.0 &= !(1 << 11);
        }
    }

    /// Get the Authoritative Answer
    ///
    /// If true, the server owns the domain
    fn aa(&self) -> bool {
        (self.0 >> 11) & 1 == 1
    }

    /// Set Truncation
    ///
    /// val should be true if message is larger than 512 bytes.
    /// is always false in UDP responses
    fn set_tc(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 10;
        } else {
            self.0 &= !(1 << 10);
        }
    }

    /// Get the Truncation value
    ///
    /// true if message is over 512 bytes
    fn tc(&self) -> bool {
        (self.0 >> 10) & 1 == 1
    }

    /// Set Recursion Desired
    ///
    /// val is true if the server should recursively resolve the query
    fn set_rd(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 9;
        } else {
            self.0 &= !(1 << 9);
        }
    }

    /// Get the Recursion Desired value
    ///
    /// is true if server should resolvve query recursively
    fn rd(&self) -> bool {
        (self.0 >> 9) & 1 == 1
    }

    /// Set Recursion Available
    ///
    /// Server sets to true if recursion is available
    fn set_ra(&mut self, val: bool) {
        if val {
            self.0 |= 1 << 8;
        } else {
            self.0 &= !(1 << 8);
        }
    }

    /// Get the Recursion Available value
    fn ra(&self) -> bool {
        (self.0 >> 8) & 1 == 1
    }

    /// Set Reserved
    ///
    /// used by DNSSEC queries. Reserved for future use at inception
    fn set_z(&mut self) {
        todo!()
    }
    fn z(&self) {
        todo!()
    }

    /// Set Response Code
    fn set_rcode(&mut self) {
        todo!()
    }

    /// Get the Response Code value
    fn rcode(&self) {
        todo!()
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
    pub fn to_bytes(&self) -> [u8; 12] {
        let mut buf = [0u8; 12];
        let mut cursor = std::io::Cursor::new(&mut buf[..]);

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
