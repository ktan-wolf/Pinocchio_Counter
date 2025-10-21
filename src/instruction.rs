#[repr(u8)]
pub enum CounterInstruction {
    Increment,
    Decrement,
    Reset,
}

impl CounterInstruction {
    pub fn unpack(input: &[u8]) -> Option<Self> {
        match input.first()? {
            0 => Some(Self::Increment),
            1 => Some(Self::Decrement),
            2 => Some(Self::Reset),
            _ => None,
        }
    }
}
