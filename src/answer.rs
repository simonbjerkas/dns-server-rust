use crate::question::Question;

use super::question::encode_name;

pub struct Answer {
    aname: Vec<u8>,
    atype: u16,
    aclass: u16,
    attl: u32,
    rdlength: u16,
    rdata: Vec<u8>,
}

impl Default for Answer {
    fn default() -> Self {
        Answer {
            aname: encode_name("codecrafters.io"),
            atype: 1,
            aclass: 1,
            attl: 60,
            rdlength: 4,
            rdata: encode_ip("8.8.8.8"),
        }
    }
}

impl Answer {
    pub fn build(question: &Question) -> Answer {
        Answer {
            aname: question.qname.clone(),
            atype: 1,
            aclass: 1,
            attl: 60,
            rdlength: 4,
            rdata: encode_ip("8.8.8.8"),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();

        out.extend_from_slice(&self.aname);
        out.extend_from_slice(&self.atype.to_be_bytes());
        out.extend_from_slice(&self.aclass.to_be_bytes());
        out.extend_from_slice(&self.attl.to_be_bytes());
        out.extend_from_slice(&self.rdlength.to_be_bytes());
        out.extend_from_slice(&self.rdata);

        out
    }
}

fn encode_ip(ip: &str) -> Vec<u8> {
    let mut out = Vec::new();

    for part in ip.split('.') {
        out.extend_from_slice(part.as_bytes());
    }

    out
}
