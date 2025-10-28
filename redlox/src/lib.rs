#![feature(try_trait_v2)]
#![feature(iterator_try_collect)]
#![feature(try_blocks)]

pub mod util;
pub mod span;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod error;
pub mod opcodes;
pub mod compiler;

#[cfg(test)]
pub mod tests;