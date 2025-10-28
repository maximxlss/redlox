use std::{fs::File, io::BufReader};
use anyhow::Result;
use redlox::compiler::Compiler;
use redlox::parser::Parse as _;
use utf8_chars::BufReadCharsExt;
use redlox::{ast, lexer::Lexer, parser::Parser, span::Node, util::string_store::StringStore};

fn main() -> Result<()> {
    let filename = "test.lox";
    let mut reader = BufReader::new(File::open(filename)?);
    let mut string_store = StringStore::new();
    let lexer = Lexer::new(reader.chars().map(|v| v.map_err(|e| e.into())), &mut string_store);
    let parser = Parser::from_lexer(lexer);
    let expr = parser.parse();

    pub fn _format(expr: &Node<ast::Expr>) -> String {
        match &expr.node {
            ast::Expr::Binary { lhs, op, rhs } => format!("Binary({}, {:?}, {})", _format(&lhs), op, _format(&rhs)),
            ast::Expr::Unary { op, operand } => format!("Unary({:?}, {})", op, _format(&operand)),
            ast::Expr::NumericLiteral(v) => format!("number:{v}"),
            ast::Expr::StringLiteral(s) => format!("string:{s}"),
            ast::Expr::Parenthesized(node) => format!("Parenthesized({})", _format(&node)),
            ast::Expr::Nothing => String::from("Nothing"),
            ast::Expr::Error(error) => format!("Err({:?})", error),
        }
    }

    println!("{}", _format(&expr));

    let mut compiler = Compiler::new();
    compiler.compile(&expr);
    
    let code = compiler.finalize();

    let reader = BufReader::new(code.bytes());
    print_opcodes_until_ret(reader)?;

    Ok(())
}

use redlox::{emit, opcodes::*};

fn _main() -> Result<()> {
    let mut buf = [0u8; 32];

    emit!(
        Opcode::LoadNumber(1.0),
        Opcode::LoadNumber(2.0),
        Opcode::Divide,
        Opcode::LoadNumber(0.5),
        Opcode::Add,
        Opcode::Ret
        => &mut buf[..]
    );

    let reader = BufReader::new(&buf[..]);
    print_opcodes_until_ret(reader)?;

    Ok(())
}
