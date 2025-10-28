use std::{fs::File, io::{BufRead as _, BufReader, Seek as _}, os::unix::fs::FileExt as _};
use crate::{lexer::Token, span::Node};
use anyhow::Result;

pub fn display_pretty_span(file: &mut File, filename: &str, node: Node<Token>) -> Result<()> {
    if let Token::EOF = node.node {
        println!("[{}:{}:{}] {:?}", filename, node.span.line, node.span.col, node.node);
        return Ok(());
    }
    let mut offset: u64 = node.span.position.try_into().unwrap();
    while offset > 0 {
        let mut buf: [u8; 1] = [0];
        file.read_exact_at(&mut buf, offset)?;
        if buf[0] == b'\n' {
            offset += 1;
            break;
        }
        offset -= 1;
    }
    file.seek(std::io::SeekFrom::Start(offset))?;
    let mut line = String::new();
    BufReader::new(&mut *file).read_line(&mut line)?;
    let line = line.strip_suffix('\n').unwrap_or(&line);
    println!("[{}:{}:{}] {:?}:", filename, node.span.line, node.span.col, node.node);
    println!("{line}");
    let spec = " ".repeat(node.span.col) + &"^".repeat(usize::min(node.span.length, line.len() - node.span.col));
    println!("{spec}");
    Ok(())
}
