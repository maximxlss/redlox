use std::io::Read;
use anyhow::Result;
use zerocopy::{KnownLayout, TryFromBytes};


pub fn try_read<
    const N: usize,
    T: TryFromBytes + KnownLayout + 'static
>(
    mut reader: impl Read,
) -> Result<T> {
    let mut buf = [0u8; N];
    reader.read_exact(&mut buf)?;
    let result = T::try_read_from_bytes(&buf);
    let result = result.map_err(|e| e.map_src(|_| Box::new(buf)));
    Ok(result?)
}