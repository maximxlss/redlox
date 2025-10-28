
#[derive(Debug, Clone, Copy)]
pub struct Span { // TODO: benchmark limited ints here
    pub line: usize,
    pub col: usize,
    pub position: usize,
    pub length: usize,
}

#[derive(Debug, Clone)]
pub struct Node<T> {
    pub span: Span,
    pub node: T
}

impl<T> Node<T> {
    pub fn until(self, other_position: usize) -> Self {
        let length = other_position - self.span.position;
        self.with_length(length)
    }

    pub fn up_to(self, other_span: Span) -> Self {
        let length = other_span.position + other_span.length - self.span.position;
        self.with_length(length)
    }

    pub fn with_length(self, length: usize) -> Self {
        Node {
            span: Span {
                length,
                ..self.span
            },
            ..self
        }
    }
}
