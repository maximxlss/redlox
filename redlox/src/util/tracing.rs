use std::io::{Read, Write};



pub struct TracingReader<R: Read> {
    reader: R,
    store: Vec<u8>
}

impl<R: Read> Read for TracingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.reader.read(buf)?;
        self.store.write_all(&buf[..n]).unwrap();
        Ok(n)
    }
}

impl<R: Read> TracingReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            store: vec![]
        }
    }

    pub fn take_trace(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.store)
    }
}

