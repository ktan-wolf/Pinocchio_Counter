use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Debug)]
pub struct CounterAccount {
    pub count: i64,
    pub authority: [u8; 32],
}
