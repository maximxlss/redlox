use crate::span::{Node, Span};

type ExprNode = Box<Node<Expr>>;

#[derive(Debug)]
pub enum Expr {
    Binary {
        lhs: ExprNode,
        op: BinaryOpKind,
        rhs: ExprNode
    },
    Unary {
        op: UnaryOpKind,
        operand: ExprNode
    },
    NumericLiteral(f64),
    StringLiteral(usize),
    Parenthesized(ExprNode),
    Nothing,
    Error(anyhow::Error)
}

#[derive(Debug)]
pub enum BinaryOpKind {
    Plus,
    Minus,
    Assign,
    Error
}

#[derive(Debug)]
pub enum UnaryOpKind {
    Minus
}


impl Expr {
    pub fn at(self, span: Span) -> Node<Expr> {
        Node { node: self, span }
    }
}
