use pinocchio::{ProgramResult, account_info::AccountInfo, entrypoint};

mod instruction;
mod processor;
mod state;

entrypoint!(process_function);

fn process_function(
    program_id: &[u8; 32],
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    processor::process(program_id, accounts, instruction_data)
}
