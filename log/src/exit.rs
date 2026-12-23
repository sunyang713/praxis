pub(crate) fn read<R>(
    byte: u8,
    proved: impl FnOnce() -> R,
    not_proved: impl FnOnce() -> R,
    declined: impl FnOnce() -> R,
    other: impl FnOnce() -> R,
) -> R {
    match byte {
        0x00 => proved(),
        0x01 => not_proved(),
        0x4d => declined(),
        _ => other(),
    }
}

pub fn coded<R>(code: i32, signed: impl FnOnce(u8) -> R, other: impl FnOnce() -> R) -> R {
    match code {
        0 => signed(0x00),
        1 => signed(0x01),
        77 => signed(0x4d),
        _ => other(),
    }
}

pub fn exit<R>(
    byte: u8,
    proved: impl FnOnce() -> R,
    not_proved: impl FnOnce() -> R,
    declined: impl FnOnce() -> R,
) -> R {
    read(byte, proved, not_proved, declined, || {
        panic!("the exit byte {byte:#04x} is none of 0x00, 0x01, and 0x4d")
    })
}
