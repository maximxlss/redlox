use anyhow::anyhow;
use crate::ast::{self, BinaryOpKind};
use crate::error::{UnexpectedEOF, UnmatchedParenthesis};
use crate::span::Node;
use crate::lexer::{Lex, Token};

pub trait Parse {
    fn parse(self) -> Node<ast::Expr>;
}

pub struct Parser<L: Lex> {
    lexer: L
}

#[derive(PartialEq, PartialOrd)]
pub enum Precedence {
    TERM,
    FACTOR,
    ATOM
}

macro_rules! errxpr {
    ($err:expr) => {
        ast::Expr::Error(anyhow!($err))
    };
}

impl<L: Lex> Parser<L> {
    pub fn from_lexer(lexer: L) -> Self {
        Parser { lexer }
    }

    pub fn parse_precedence(&mut self, min_precedence: Precedence) -> Node<ast::Expr> {
        let &Node { node: ref prefix, span: prefix_span } = self.lexer.peek();
        let mut lhs = match prefix {
            Token::EOF => errxpr!(UnexpectedEOF).at(prefix_span),
            Token::Error(_) => {
                let Node { node: Token::Error(err), .. } = self.lexer.next() else {
                    unreachable!("Lexer next returned unexpected token")
                };
                errxpr!(err).at(prefix_span)
            }
            Token::LParen => {
                self.lexer.next();
                let inner = self.parse_precedence(Precedence::TERM);
                let &Node { node: ref following, span: following_span } = self.lexer.peek();
                match following {
                    Token::RParen => {
                        self.lexer.next();
                        ast::Expr::Parenthesized(Box::new(inner)).at(prefix_span).up_to(following_span)
                    },
                    _ => errxpr!(UnmatchedParenthesis(Box::new(inner))).at(prefix_span).up_to(following_span)
                }
            },
            Token::Minus => {
                self.lexer.next();
                let inner = self.parse_precedence(Precedence::ATOM);
                let inner_span = inner.span;
                ast::Expr::Unary {
                    op: ast::UnaryOpKind::Minus,
                    operand: Box::new(inner)
                }.at(prefix_span).up_to(inner_span)
            },
            Token::NumericLiteral(value) => {
                let value = *value;
                self.lexer.next();
                ast::Expr::NumericLiteral(value).at(prefix_span)
            },
            Token::StringLiteral(_) => todo!("string literals in parse"),
            _ => ast::Expr::Nothing.at(prefix_span).with_length(1)
        };
        
        loop {
            let &Node { node: ref infix, span: infix_span } = self.lexer.peek();
            match infix {
                Token::Error(_) | Token::NumericLiteral(_) | Token::StringLiteral(_)
                if min_precedence == Precedence::TERM => { // a guess: an operator was skipped, pretend there's an operator
                    let op = BinaryOpKind::Error;
                    let rhs = Box::new(self.parse_precedence(Precedence::TERM));
                    lhs = ast::Expr::Binary { lhs: Box::new(lhs), op, rhs }.at(prefix_span).up_to(infix_span)
                },
                Token::LParen => todo!("parsing calls"),
                Token::Minus if Precedence::TERM >= min_precedence => {
                    self.lexer.next();
                    let op = BinaryOpKind::Minus;
                    let rhs = Box::new(self.parse_precedence(Precedence::FACTOR));
                    lhs = ast::Expr::Binary { lhs: Box::new(lhs), op, rhs }.at(prefix_span).up_to(infix_span)
                },
                Token::Plus if Precedence::TERM >= min_precedence => {
                    self.lexer.next();
                    let op = BinaryOpKind::Plus;
                    let rhs = Box::new(self.parse_precedence(Precedence::FACTOR));
                    lhs = ast::Expr::Binary { lhs: Box::new(lhs), op, rhs }.at(prefix_span).up_to(infix_span)
                },
                Token::Assign if Precedence::TERM >= min_precedence => {
                    self.lexer.next();
                    let op = BinaryOpKind::Assign;
                    let rhs = Box::new(self.parse_precedence(Precedence::TERM));
                    lhs = ast::Expr::Binary { lhs: Box::new(lhs), op, rhs }.at(prefix_span).up_to(infix_span)
                },
                _ => return lhs // presumably, expression ended.
            }
        }
    }
}

impl<L: Lex> Parse for Parser<L> {
    fn parse(mut self) -> Node<ast::Expr> {
        self.parse_precedence(Precedence::TERM)
    }
}
