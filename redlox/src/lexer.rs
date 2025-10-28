use std::iter::once;

use anyhow::{anyhow, Result};
use crate::span::{Node, Span};
use crate::util::line_counter::LineCountingPeekable;
use crate::util::string_store::{StringStore, StringStoreIndex};


pub trait Lex {
    fn next(&mut self) -> Node<Token>;
    fn peek(&mut self) -> &Node<Token>;   
}

#[derive(Debug)]
pub enum Token {
    EOF,
    Error(anyhow::Error),
    LParen,
    RParen,
    NumericLiteral(f64),
    StringLiteral(StringStoreIndex),
    Minus,
    Plus,
    Assign,
}

impl Token {
    pub fn at(self, span: Span) -> Node<Token> {
        Node { node: self, span }
    }

    pub fn is_some(&self) -> bool {
        match self {
            Token::EOF => false,
            _ => true
        }
    }
}

pub struct Lexer<'a, I>
where 
    I: Iterator<Item = Result<char>>
{
    reader: LineCountingPeekable<I>,
    next: Option<Node<Token>>,
    string_store: &'a mut StringStore
}

// TODO: reimplement "new Lexer at given position in the file"?
impl<'a, I> Lexer<'a, I>
where
    I: Iterator<Item = Result<char>>
{
    pub fn new(reader: I, string_store: &'a mut StringStore) -> Self {
        Self {
            reader: LineCountingPeekable::new(reader),
            next: None,
            string_store
        }
    }

    fn advance(&mut self) -> Node<Token> {
        self.reader.take_while_char(|c| c.is_whitespace()).consume();
        let span = self.reader.next_span();
        match self.reader.next() {
            None => Token::EOF.at(span),
            Some(Ok(t)) => match t {
                '(' => Token::LParen.at(span),
                ')' => Token::RParen.at(span),
                '-' => Token::Minus.at(span),
                '+' => Token::Plus.at(span),
                '=' => Token::Assign.at(span),
                '0'..'9' => { // TODO: add hexadecimal; TODO: add floating-point
                    let inner: String = once(t).chain(self.reader.take_while_char(|c| c.is_digit(10))).collect();
                    let token = match inner.parse() {
                        Ok(v) => Token::NumericLiteral(v),
                        Err(e) => Token::Error(e.into())
                    };
                    let end = self.reader.next_position();
                    token.at(span).until(end)
                }
                '"' => { // TODO: add escapes
                    let token = self.reader.take_while_char(|c| c != '"').collect();
                    let uid = self.string_store.put(token);
                    self.reader.next();
                    let end = self.reader.next_position();
                    Token::StringLiteral(uid).at(span).until(end)
                }
                t => Token::Error(anyhow!("Unexpected {t}")).at(span)
            },
            Some(Err(e)) => Token::Error(e.into()).at(span),
        }
    }
}

impl<'a, I> Lex for Lexer<'a, I>
where
    I: Iterator<Item = Result<char>>
{
    fn next(&mut self) -> Node<Token> {
        let current = self.next.take().unwrap_or_else(|| self.advance());
        self.next = Some(self.advance());
        current
    }

    fn peek(&mut self) -> &Node<Token> {
        if self.next.is_none() {
            self.next = Some(self.advance());
        }
        self.next.as_ref().unwrap()
    }
}
