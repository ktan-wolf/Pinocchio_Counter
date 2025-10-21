use crate::{instruction::CounterInstruction, state::CounterAccount};
use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{ProgramResult, account_info::AccountInfo, program_error::ProgramError};
use std::io::Cursor;

pub fn process(
    _program_id: &[u8; 32],
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction =
        CounterInstruction::unpack(instruction_data).ok_or(ProgramError::InvalidInstructionData)?;

    let account = &accounts[0];
    let mut data = account.try_borrow_mut_data()?;

    let mut counter =
        CounterAccount::try_from_slice(&data).map_err(|_| ProgramError::InvalidAccountData)?;

    let signer = accounts[1].key();
    if signer != &counter.authority {
        return Err(ProgramError::InvalidAccountOwner);
    }

    match instruction {
        CounterInstruction::Increment => counter.count += 1,
        CounterInstruction::Decrement => counter.count -= 1,
        CounterInstruction::Reset => counter.count = 0,
    }

    // ✅ Serialize directly into the account’s data buffer
    let mut writer = Cursor::new(&mut *data);
    counter
        .serialize(&mut writer)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    Ok(())
}

