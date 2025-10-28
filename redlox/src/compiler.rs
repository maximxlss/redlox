use crate::{ast, opcodes::{Opcode, OpcodeChunk}, parser::Parse, span::Node};

pub struct Compiler {
    code: OpcodeChunk
}

impl Compiler {
    pub fn new() -> Self {
        Compiler {
            code: OpcodeChunk::new()
        }
    }

    pub fn compile(&mut self, node: &Node<ast::Expr>) {
        match &node.node {
            ast::Expr::Binary { lhs, op, rhs } => {
                self.compile(lhs);
                self.compile(rhs);
                match op {
                    ast::BinaryOpKind::Plus => self.code.emit(Opcode::Add),
                    ast::BinaryOpKind::Minus => self.code.emit(Opcode::Subtract),
                    ast::BinaryOpKind::Assign => todo!("compiling assignment"),
                    ast::BinaryOpKind::Error => self.code.emit(Opcode::Trap),
                }
            },
            ast::Expr::Unary { op, operand } => {
                self.compile(operand);
                match op {
                    ast::UnaryOpKind::Minus => self.code.emit(Opcode::Negate),
                }
            },
            ast::Expr::NumericLiteral(value) => {
                self.code.emit(Opcode::LoadNumber(*value));
            },
            ast::Expr::StringLiteral(_) => {
                todo!("compiling string literal");
            },
            ast::Expr::Parenthesized(node) => {
                self.compile(node);
            },
            ast::Expr::Nothing => self.code.emit(Opcode::Trap),
            ast::Expr::Error(_) => self.code.emit(Opcode::Trap),
        }
    }

    pub fn finalize(mut self) -> OpcodeChunk {
        self.code.emit(Opcode::Ret);
        self.code
    }
}
