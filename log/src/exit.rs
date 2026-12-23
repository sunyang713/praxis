pub(crate) fn read<R>(
    byte: u8,
    proved: impl FnOnce() -> R,
    not_proved: impl FnOnce() -> R,
    other: impl FnOnce() -> R,
) -> R {
    match byte {
        0x00 => proved(),
        0x01 => not_proved(),
        _ => other(),
    }
}

pub fn exit<R>(byte: u8, proved: impl FnOnce() -> R, not_proved: impl FnOnce() -> R) -> R {
    read(byte, proved, not_proved, || {
        panic!("the exit byte {byte:#04x} is neither 0x00 nor 0x01")
    })
}
