pub struct Question {
    qname: Vec<u8>,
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
