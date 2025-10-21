use anchor_lang::prelude::*;

declare_id!("DubAw3QGR5fdCdSDkAftx4VzV1mzacRH2Xr8NFgpLimi");

#[program]
pub mod counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let mut counter: u64 = 0;

        let result = loop {
            counter +=1;
            if counter == 10 {
                break counter;
        }};
        msg!("Counter reached: {}", result);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
