use anyhow::Result;
use crate::span::Span;

pub struct LineCountingPeekable<I: Iterator<Item = Result<char>>> {
    line: usize,
    col: usize,
    pos: usize,
    next: Option<Result<char>>,
    inner: I
}

impl<R: Iterator<Item = Result<char>>> Iterator for LineCountingPeekable<R> {
    type Item = Result<char>;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.next.take().or_else(|| self.inner.next());
        if let Some(Ok(c)) = item {
            self.pos += 1;
            self.col += 1;
            if c == '\n' {
                self.line += 1;
                self.col = 0;
            }
        }
        self.next = self.inner.next();
        item
    }
}

impl<R: Iterator<Item = Result<char>>> LineCountingPeekable<R> {
    pub fn peek(&self) -> &Option<Result<char>> {
        &self.next
    }

    pub fn take_if<P>(&mut self, predicate: P) -> Option<char>
    where
        P: FnOnce(char) -> bool
    {
        match self.peek() {
            Some(Ok(c)) if predicate(*c) => {
                let c = *c;
                self.next();
                Some(c)
            },
            _ => None
        }
    }

    pub fn take_while_char<P>(&mut self, predicate: P) -> LineCountingPeekableWhileIt<R, P>
    where
        P: FnMut(char) -> bool
    {
        LineCountingPeekableWhileIt {
            inner: self,
            predicate
        }
    }
    
    pub fn next_span(&self) -> Span {
        Span {
            line: self.line,
            col: self.col,
            position: self.pos,
            length: 1,
        }
    }

    pub fn next_position(&self) -> usize {
        self.pos
    }

    pub fn new(inner: R) -> Self {
        Self {
            line: 0,
            col: 0,
            pos: 0,
            next: None,
            inner,
        }
    }
}

pub struct LineCountingPeekableWhileIt<'a, I, P>
where 
    I: Iterator<Item = Result<char>>,
    P: FnMut(char) -> bool
{
    inner: &'a mut LineCountingPeekable<I>,
    predicate: P
}

impl<'a, I, P> Iterator for LineCountingPeekableWhileIt<'a, I, P>
where
    I: Iterator<Item = Result<char>>,
    P: FnMut(char) -> bool
{
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.take_if(&mut self.predicate)
    }
}

impl<'a, I, P> LineCountingPeekableWhileIt<'a, I, P>
where
    I: Iterator<Item = Result<char>>,
    P: FnMut(char) -> bool
{
    pub fn consume(self) {
        self.for_each(drop);
    }
}
