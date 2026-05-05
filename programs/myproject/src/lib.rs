use anchor_lang::prelude::*;

declare_id!("6n3w4upf2aobjRfnRw641K7mRiPtpDTMvURiseW6smcF");

#[program]
pub mod myproject {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
