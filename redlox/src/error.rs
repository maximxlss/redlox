use std::{error::Error, fmt::Display};

use crate::{ast, span::Node};

#[derive(Debug)]
pub struct UnexpectedEOF;

impl Display for UnexpectedEOF {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Unexpected EOF")
    }
}

impl Error for UnexpectedEOF {}

#[derive(Debug)]
pub struct UnmatchedParenthesis(pub Box<Node<ast::Expr>>);

impl Display for UnmatchedParenthesis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Unmatched Parenthesis around {:?}", self.0))
    }
}

impl Error for UnmatchedParenthesis {}
