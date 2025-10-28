#[macro_export]
macro_rules! emit {
    ($($opcode:expr),* => $writer:expr) => {
        let mut ___emit_writer = $writer; 
        $(($opcode).write_with_discriminant(&mut ___emit_writer)?);*;
        drop(___emit_writer);
    };
}
