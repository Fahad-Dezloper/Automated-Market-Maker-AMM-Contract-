use anchor_lang::prelude::*;
use anchor_spl::token::{TokenAccount, Token};

declare_id!("C6G4PFLAY9Fais8C3oD69jy4a3QkH3D77kXVP6Dr9wJ6");

#[account]
pub struct Pool {
    pub token_a_vault: Pubkey,
    pub token_b_vault: Pubkey,
}

#[program]
pub mod baked_amm {
    use anchor_spl::token::{self, Transfer};

    use super::*;

    pub fn pool(ctx: Context<InitializePool>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.token_a_vault = ctx.accounts.token_a_vault.key();
        pool.token_b_vault = ctx.accounts.token_b_vault.key();
        Ok(())
    }

    pub fn Swap(ctx: Context<Swapctx>, amount_in: u64, from_a_to_b: bool) -> Result<()>{
        let pool = &ctx.accounts.pool;

        let (input_vault, output_vault) = if from_a_to_b {
            (&ctx.accounts.token_a_vault, &ctx.accounts.token_b_vault)
        } else {
            (&ctx.accounts.token_b_vault, &ctx.accounts.token_a_vault)
        };

        let input_amount = amount_in;
        let input_reserve = input_vault.amount;
        let output_reserve = output_vault.amount;

        let input_amount_with_fee = input_amount * 997; // fees 0.3%

        let numerator = input_amount_with_fee * output_reserve;
        let denominator = input_reserve * 1000 + input_amount_with_fee;

        let amount_out = numerator / denominator;

        let cpi_account = Transfer {
            from: ctx.accounts.user_input.to_account_info(),
            to: ctx.accounts.token_a_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info()
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_account);
        token::transfer(cpi_ctx, amount_in)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(init, payer = payer, space = 8 + 32 + 32)]
    pub pool: Account<'info, Pool>,
    
    pub token_a_vault: Account<'info, TokenAccount>,
    pub token_b_vault: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Swapctx<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,

    #[account(mut)]
    pub user: Signer<'info>, 

    #[account(mut)]
    pub user_input: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_output: Account<'info, TokenAccount>,

    #[account(mut)]
    pub token_a_vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub token_b_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}




