use std::io::Read;

use anyhow::Result;
use redlox_derive::{packed_enum, try_read_packed_enum_from};
use crate::util::tracing::TracingReader;


#[packed_enum]
enum Opcode {
    Ret,
    LoadNumber(f64),
    Add,
    Subtract,
    Multiply,
    Divide,
    Negate,
    Trap,
}

#[derive(Default)]
pub struct OpcodeChunk(Vec<u8>);

impl OpcodeChunk {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn emit(&mut self, opcode: impl OpcodeT) {
        opcode.write_with_discriminant(&mut self.0).unwrap();
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

pub fn print_opcodes_until_ret(reader: impl Read) -> Result<()> {
    pub fn print_opcode(bytes: Vec<u8>, mnemonic: &str) {
        let bytes_str: String = bytes
            .into_iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<String>>()
            .join(" ");
        let spaces = " ".repeat(20 - mnemonic.len());
        println!("{mnemonic}{spaces}|\t{bytes_str}");
    }

    let mut reader = TracingReader::new(reader);
    let mut should_leave = false;

    while !should_leave {
        use Opcode::*;
        let mnemonic = try_read_packed_enum_from! { &mut reader: OpcodeD
            Ret => {
                should_leave = true;
                format!("ret")
            },
            LoadNumber(v) => {
                format!("load {v}")
            },
            Add => {
                format!("add")
            },
            Subtract => {
                format!("sub")
            },
            Multiply => {
                format!("mul")
            },
            Divide => {
                format!("div")
            },
            Negate => {
                format!("neg")
            },
            Trap => {
                format!("trap")
            }
        };
        print_opcode(reader.take_trace(), &mnemonic);
    }
    
    Ok(())
}
