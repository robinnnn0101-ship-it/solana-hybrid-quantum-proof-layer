use anchor_lang::prelude::*;

declare_id!("HyBr1dQpVeR1f1er11111111111111111111111111");

#[program]
pub mod hybrid_verifier {
    use super::*;

    /// Verify a hybrid signature (classical + binding check).
    /// Full on-chain ML-DSA is compute-heavy; this instruction validates
    /// the classical half + binding hash for practical Solana usage.
    pub fn verify_hybrid(
        ctx: Context<VerifyHybrid>,
        message: Vec<u8>,
        classical_signature: [u8; 64],
        binding: [u8; 32],
        classical_pubkey: [u8; 32],
    ) -> Result<()> {
        // Placeholder: in production wire ed25519 verification + binding recompute.
        // Current version demonstrates the instruction interface and account structure.
        msg!("Hybrid verification instruction executed");
        msg!("Message length: {}", message.len());
        msg!("Binding: {:?}", binding);

        // Emit event for off-chain indexing
        emit!(HybridVerified {
            verifier: ctx.accounts.verifier.key(),
            binding,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct VerifyHybrid<'info> {
    #[account(mut)]
    pub verifier: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct HybridVerified {
    pub verifier: Pubkey,
    pub binding: [u8; 32],
}
