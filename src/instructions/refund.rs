use pinocchio::{instruction::Instruction, program_error::ProgramError, pubkey::Pubkey, ProgramResult, account_info::AccountInfo};
use pinocchio_token::instructions::{CloseAccount, Transfer};
use crate::state::Escrow;
use crate::instructions::helpers::{ProgramAccount, ProgramAccountInit, MintInterface, SignerAccount, AssociatedTokenAccount, AssociatedTokenAccountCheck, AccountCheck, TokenAccountInterface, AccountClose};
use crate::instructions::helpers::AssociatedTokenAccountInit;
use pinocchio::pubkey::create_program_address;
use pinocchio_token::state::TokenAccount;
use pinocchio::instruction::{Signer, Seed};
pub struct RefundAccounts<'a> {
    pub maker: &'a AccountInfo,
    pub escrow: &'a AccountInfo,
    pub mint_a: &'a AccountInfo,
    pub vault: &'a AccountInfo,
    pub maker_ata_a: &'a AccountInfo,
    pub system_program: &'a AccountInfo,
    pub token_program: &'a AccountInfo,
    pub associated_token_program: &'a AccountInfo,
}

impl<'a> TryFrom<&'a [AccountInfo]> for RefundAccounts<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let [maker, 
            escrow, 
            mint_a, 
            vault, 
            maker_ata_a, 
            system_program, 
            token_program, 
            associated_token_program, 
            ] = accounts else {
                return Err(ProgramError::NotEnoughAccountKeys);
        };

        // Basic Accounts Checks
        SignerAccount::check(maker)?;
        ProgramAccount::check(escrow)?;
        MintInterface::check(mint_a)?;
        // AssociatedTokenAccount::check(maker_ata_a, maker, mint_a, token_program)?;

        // Return the accounts
        Ok(Self {
            maker,
            escrow,
            mint_a,
            vault,
            maker_ata_a,
            system_program,
            token_program,
            associated_token_program
        })
    }
}

pub struct Refund<'a> {
    pub accounts: RefundAccounts<'a>,
}

impl<'a> TryFrom<&'a [AccountInfo]> for Refund<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let accounts = RefundAccounts::try_from(accounts)?;

        // Initialize necessary accounts
        AssociatedTokenAccount::init_if_needed(
            accounts.maker_ata_a,
            accounts.mint_a,
            accounts.maker,
            accounts.maker,
            accounts.system_program,
            accounts.token_program,
        )?;

        Ok(Self {
            accounts,
        })
    }
}

impl<'a> Refund<'a> {
    pub const DISCRIMINATOR: &'a u8 = &2;

    pub fn process(&self) -> ProgramResult {
        let (receive_amount, seed_value, bump_value) = {
        let data = self.accounts.escrow.try_borrow_data()?;
        let escrow = Escrow::load(&data)?;
        
        // Check if the escrow is valid
        let escrow_key = create_program_address(&[b"escrow", self.accounts.maker.key(), &escrow.seed.to_le_bytes(), &escrow.bump], &crate::ID)?;
        if &escrow_key != self.accounts.escrow.key() {
            return Err(ProgramError::InvalidAccountOwner);
        }
        
        // Extract the values we need, not references
        (escrow.receive, escrow.seed, escrow.bump)
    }; 

    let seed_binding = seed_value.to_le_bytes();
    let bump_binding = bump_value;
    let escrow_seeds = [
        Seed::from(b"escrow"),
        Seed::from(self.accounts.maker.key().as_ref()),
        Seed::from(&seed_binding),
        Seed::from(&bump_binding),
    ];
    let signer = Signer::from(&escrow_seeds);

    let amount = {
        let vault_token_account = TokenAccount::from_account_info(self.accounts.vault)?;
        vault_token_account.amount()
    };

    Transfer {
        from: self.accounts.vault,
        to: self.accounts.maker_ata_a,
        authority: self.accounts.escrow,
        amount,
    }.invoke_signed(&[signer.clone()])?;

    CloseAccount {
        account: self.accounts.vault,
        destination: self.accounts.maker,
        authority: self.accounts.escrow,
    }
    .invoke_signed(&[signer.clone()])?;



    ProgramAccount::close(self.accounts.escrow, self.accounts.maker)?;

    Ok(())
    }
}
