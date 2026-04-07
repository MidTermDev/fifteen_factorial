use anchor_lang::prelude::*;

declare_id!("Petb7MVda4xGAtWWvAKx8ocNgPHSAr5curERHtpuApa");

// =============================================================================
// 15! — The Composable DeFi Primitive Engine
// =============================================================================
//
// Thesis: We don't need a million contracts. We need 15 bug-free, immutable
// primitives that compose into 1,307,674,368,000 (15!) unique permutations.
//
// Each primitive is an atomic financial operation. A "Product" is an ordered
// pipeline of primitives. When executed, value flows through each stage
// sequentially — like Unix pipes for money.
//
// The 15 Primitives:
//  0. Transfer     — move tokens A→B
//  1. Swap         — exchange token X for token Y (AMM)
//  2. Lend         — deposit into a lending pool
//  3. Borrow       — take a loan against collateral
//  4. Stake        — lock tokens for yield/governance
//  5. Unstake      — withdraw staked tokens
//  6. Split        — divide flow into N weighted streams
//  7. Merge        — combine multiple streams into one
//  8. Gate         — conditional pass/fail (oracle, time, balance)
//  9. Fee          — extract a basis-point fee to a recipient
// 10. Mint         — create synthetic/wrapped tokens
// 11. Burn         — destroy synthetic/wrapped tokens
// 12. Escrow       — time-locked or condition-locked hold
// 13. Auction      — price discovery via dutch/english auction
// 14. Oracle       — fetch and attest external price data
//
// Any ordered subset of these 15 primitives defines a unique financial product.
// Permutations of all 15 = 15! = 1,307,674,368,000 possible products.
// Even picking just 3 from 15 = 15×14×13 = 2,730 products.
//
// One contract. Infinite finance.
// =============================================================================

/// Maximum number of primitives in a single product pipeline.
const MAX_PIPELINE_LEN: usize = 15;

/// Maximum number of parameters per primitive stage.
const MAX_PARAMS: usize = 4;

/// The 15 atomic financial primitives.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Primitive {
    Transfer = 0,
    Swap = 1,
    Lend = 2,
    Borrow = 3,
    Stake = 4,
    Unstake = 5,
    Split = 6,
    Merge = 7,
    Gate = 8,
    Fee = 9,
    Mint = 10,
    Burn = 11,
    Escrow = 12,
    Auction = 13,
    Oracle = 14,
}

/// Condition types for the Gate primitive.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum GateCondition {
    /// Pipeline proceeds only after this unix timestamp.
    TimeLock = 0,
    /// Pipeline proceeds only if account balance >= threshold.
    BalanceMin = 1,
    /// Pipeline proceeds only if oracle price is within params.
    PriceRange = 2,
    /// Always passes — used as a no-op placeholder.
    Always = 3,
}

/// A single stage in a product pipeline.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug)]
pub struct Stage {
    /// Which primitive this stage executes.
    pub primitive: Primitive,
    /// Up to MAX_PARAMS u64 parameters whose meaning depends on the primitive:
    ///   Transfer: [amount, _, _, _]
    ///   Swap:     [amount_in, min_amount_out, _, _]
    ///   Lend:     [amount, _, _, _]
    ///   Borrow:   [amount, collateral_amount, _, _]
    ///   Stake:    [amount, lock_period, _, _]
    ///   Unstake:  [amount, _, _, _]
    ///   Split:    [weight_a_bps, weight_b_bps, _, _]
    ///   Merge:    [_, _, _, _]
    ///   Gate:     [condition(u8), param1, param2, _]
    ///   Fee:      [basis_points, _, _, _]
    ///   Mint:     [amount, _, _, _]
    ///   Burn:     [amount, _, _, _]
    ///   Escrow:   [amount, unlock_time, _, _]
    ///   Auction:  [start_price, end_price, duration, _]
    ///   Oracle:   [max_staleness_secs, _, _, _]
    pub params: [u64; MAX_PARAMS],
}

/// A Product is an on-chain definition of a composable financial instrument.
/// It is simply an ordered list of primitive stages — a pipeline.
#[account]
pub struct Product {
    /// The authority who created this product definition.
    pub authority: Pubkey,
    /// Human-readable label (max 32 bytes).
    pub label: [u8; 32],
    /// Number of active stages in the pipeline (1..=15).
    pub stage_count: u8,
    /// The ordered pipeline of primitive stages.
    pub stages: [Stage; MAX_PIPELINE_LEN],
    /// Whether this product is frozen (immutable once proven correct).
    pub frozen: bool,
    /// Bump seed for PDA derivation.
    pub bump: u8,
    /// Execution counter — how many times this pipeline has been run.
    pub executions: u64,
    /// Creation slot.
    pub created_at_slot: u64,
}

/// An Execution represents a single run through a product pipeline.
/// It tracks progress stage-by-stage so pipelines can be executed
/// across multiple transactions if needed (for complex Gate conditions).
#[account]
pub struct Execution {
    /// The product being executed.
    pub product: Pubkey,
    /// The user executing the pipeline.
    pub executor: Pubkey,
    /// Current stage index (0-based). When == stage_count, execution is complete.
    pub current_stage: u8,
    /// Running value flowing through the pipeline (in lamports or smallest unit).
    pub flowing_value: u64,
    /// Status of the execution.
    pub status: ExecutionStatus,
    /// Bump seed.
    pub bump: u8,
    /// Per-stage output log (value after each stage).
    pub stage_outputs: [u64; MAX_PIPELINE_LEN],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ExecutionStatus {
    /// Pipeline is actively being processed.
    Active = 0,
    /// Pipeline completed all stages successfully.
    Completed = 1,
    /// Pipeline halted at a Gate condition.
    Halted = 2,
    /// Pipeline was cancelled by the executor.
    Cancelled = 3,
}

// =============================================================================
// Program
// =============================================================================

#[program]
pub mod fifteen_factorial {
    use super::*;

    /// Create a new composable product by defining an ordered pipeline of primitives.
    /// This is the "define your financial instrument" instruction.
    pub fn create_product(
        ctx: Context<CreateProduct>,
        label: [u8; 32],
        stages: Vec<Stage>,
    ) -> Result<()> {
        require!(
            !stages.is_empty() && stages.len() <= MAX_PIPELINE_LEN,
            FifteenError::InvalidPipelineLength
        );

        // Validate no duplicate primitives in adjacent positions (optional constraint
        // to encourage meaningful composition rather than no-op repetition).
        for window in stages.windows(2) {
            require!(
                window[0].primitive != window[1].primitive,
                FifteenError::AdjacentDuplicatePrimitive
            );
        }

        // Validate Fee basis points are sane (max 10000 = 100%).
        for stage in &stages {
            if stage.primitive == Primitive::Fee {
                require!(
                    stage.params[0] <= 10_000,
                    FifteenError::InvalidFeeParams
                );
            }
        }

        let product = &mut ctx.accounts.product;
        product.authority = ctx.accounts.authority.key();
        product.label = label;
        product.stage_count = stages.len() as u8;
        product.frozen = false;
        product.bump = ctx.bumps.product;
        product.executions = 0;
        product.created_at_slot = Clock::get()?.slot;

        // Copy stages into the fixed-size array.
        let mut pipeline = [Stage {
            primitive: Primitive::Transfer,
            params: [0u64; MAX_PARAMS],
        }; MAX_PIPELINE_LEN];
        for (i, stage) in stages.iter().enumerate() {
            pipeline[i] = *stage;
        }
        product.stages = pipeline;

        msg!(
            "Product created: {} stages, {} possible permutations of 15 primitives = 15! = 1,307,674,368,000",
            product.stage_count,
            permutation_count(product.stage_count as u64)
        );

        Ok(())
    }

    /// Freeze a product, making it immutable. Once frozen, the pipeline definition
    /// can never be changed — it becomes a permanent, trustless financial primitive.
    pub fn freeze_product(ctx: Context<FreezeProduct>) -> Result<()> {
        let product = &mut ctx.accounts.product;
        require!(
            product.authority == ctx.accounts.authority.key(),
            FifteenError::Unauthorized
        );
        product.frozen = true;
        msg!("Product frozen — now immutable and composable forever.");
        Ok(())
    }

    /// Begin executing a product pipeline. Creates an Execution account that
    /// tracks progress through each stage.
    pub fn begin_execution(
        ctx: Context<BeginExecution>,
        initial_value: u64,
    ) -> Result<()> {
        require!(initial_value > 0, FifteenError::ZeroValue);

        let execution = &mut ctx.accounts.execution;
        execution.product = ctx.accounts.product.key();
        execution.executor = ctx.accounts.executor.key();
        execution.current_stage = 0;
        execution.flowing_value = initial_value;
        execution.status = ExecutionStatus::Active;
        execution.bump = ctx.bumps.execution;
        execution.stage_outputs = [0u64; MAX_PIPELINE_LEN];

        let product = &mut ctx.accounts.product;
        product.executions = product.executions.checked_add(1).unwrap();

        msg!(
            "Execution started: flowing {} through {} stages",
            initial_value,
            product.stage_count
        );
        Ok(())
    }

    /// Advance the execution by one stage. This is where each primitive's logic
    /// is applied to the flowing value.
    ///
    /// In a production system, each primitive would CPI into specialized programs
    /// (e.g., Swap → Jupiter, Lend → Marginfi, Oracle → Pyth). Here we implement
    /// the core accounting logic to demonstrate composability.
    pub fn crank_stage(ctx: Context<CrankStage>) -> Result<()> {
        let execution = &mut ctx.accounts.execution;
        let product = &ctx.accounts.product;

        require!(
            execution.status == ExecutionStatus::Active,
            FifteenError::ExecutionNotActive
        );
        require!(
            execution.current_stage < product.stage_count,
            FifteenError::PipelineComplete
        );

        let idx = execution.current_stage as usize;
        let stage = &product.stages[idx];
        let value = execution.flowing_value;

        let clock = Clock::get()?;

        // Apply the primitive's transformation to the flowing value.
        let new_value = match stage.primitive {
            Primitive::Transfer => {
                // Pass-through: value moves to next stage unchanged.
                // In production: SPL token transfer CPI.
                msg!("Stage {}: Transfer {} tokens", idx, value);
                value
            }
            Primitive::Swap => {
                // Simulated swap with slippage check.
                // params[0] = amount_in, params[1] = min_amount_out
                let min_out = stage.params[1];
                // In production: CPI to DEX aggregator.
                // Simulated 1:1 swap for demonstration.
                let output = value;
                require!(output >= min_out, FifteenError::SlippageExceeded);
                msg!("Stage {}: Swap {} → {} (min: {})", idx, value, output, min_out);
                output
            }
            Primitive::Lend => {
                // Deposit into lending protocol, receive receipt tokens.
                msg!("Stage {}: Lend {}", idx, value);
                value // receipt tokens 1:1 for demo
            }
            Primitive::Borrow => {
                // Borrow against collateral.
                // params[0] = borrow amount, params[1] = collateral required
                let borrow_amount = stage.params[0];
                require!(value >= stage.params[1], FifteenError::InsufficientCollateral);
                msg!("Stage {}: Borrow {} against {} collateral", idx, borrow_amount, value);
                borrow_amount
            }
            Primitive::Stake => {
                // Lock tokens for staking.
                msg!("Stage {}: Stake {} for {} slots", idx, value, stage.params[1]);
                value
            }
            Primitive::Unstake => {
                msg!("Stage {}: Unstake {}", idx, value);
                value
            }
            Primitive::Split => {
                // Split the flow by basis points into stream A.
                // params[0] = weight_a in bps (out of 10000).
                let weight_bps = stage.params[0];
                require!(weight_bps <= 10_000, FifteenError::InvalidSplitWeights);
                let stream_a = value
                    .checked_mul(weight_bps)
                    .unwrap()
                    .checked_div(10_000)
                    .unwrap();
                msg!("Stage {}: Split {} → {} ({}bps)", idx, value, stream_a, weight_bps);
                stream_a
            }
            Primitive::Merge => {
                // Merge is a passthrough — in production, accumulates multiple inputs.
                msg!("Stage {}: Merge {}", idx, value);
                value
            }
            Primitive::Gate => {
                // Conditional gate. If condition not met, execution halts.
                let condition = stage.params[0] as u8;
                let passed = match condition {
                    0 => {
                        // TimeLock: params[1] = required unix timestamp
                        let now = clock.unix_timestamp as u64;
                        now >= stage.params[1]
                    }
                    1 => {
                        // BalanceMin: params[1] = minimum balance
                        value >= stage.params[1]
                    }
                    3 => true, // Always
                    _ => false,
                };

                if !passed {
                    execution.status = ExecutionStatus::Halted;
                    execution.stage_outputs[idx] = value;
                    msg!("Stage {}: Gate HALTED (condition {} not met)", idx, condition);
                    return Ok(());
                }
                msg!("Stage {}: Gate PASSED", idx);
                value
            }
            Primitive::Fee => {
                // Extract fee in basis points.
                let fee_bps = stage.params[0];
                let fee = value
                    .checked_mul(fee_bps)
                    .unwrap()
                    .checked_div(10_000)
                    .unwrap();
                let remainder = value.checked_sub(fee).unwrap();
                msg!("Stage {}: Fee {} bps ({} fee, {} remaining)", idx, fee_bps, fee, remainder);
                remainder
            }
            Primitive::Mint => {
                // Mint synthetic tokens. In production: CPI to token program.
                let amount = stage.params[0];
                let minted = if amount > 0 { amount } else { value };
                msg!("Stage {}: Mint {}", idx, minted);
                minted
            }
            Primitive::Burn => {
                let amount = stage.params[0];
                let burned = if amount > 0 && amount <= value { amount } else { value };
                let remaining = value.checked_sub(burned).unwrap();
                msg!("Stage {}: Burn {}, remaining {}", idx, burned, remaining);
                remaining
            }
            Primitive::Escrow => {
                // Lock value until unlock_time.
                let unlock_time = stage.params[1];
                let now = clock.unix_timestamp as u64;
                if now < unlock_time {
                    execution.status = ExecutionStatus::Halted;
                    execution.stage_outputs[idx] = value;
                    msg!("Stage {}: Escrow LOCKED until {}", idx, unlock_time);
                    return Ok(());
                }
                msg!("Stage {}: Escrow RELEASED", idx);
                value
            }
            Primitive::Auction => {
                // Dutch auction price decay.
                // params[0] = start_price, params[1] = end_price, params[2] = duration_slots
                let start = stage.params[0];
                let end = stage.params[1];
                let duration = stage.params[2];
                let elapsed = clock.slot.saturating_sub(
                    // Use execution creation as auction start — simplified.
                    clock.slot.saturating_sub(duration / 2) // mid-auction for demo
                );
                let current_price = if duration == 0 {
                    end
                } else {
                    let decay = start
                        .saturating_sub(end)
                        .checked_mul(elapsed.min(duration))
                        .unwrap()
                        .checked_div(duration)
                        .unwrap();
                    start.saturating_sub(decay)
                };
                msg!("Stage {}: Auction price = {}", idx, current_price);
                current_price.min(value)
            }
            Primitive::Oracle => {
                // In production: CPI to Pyth/Switchboard, validate staleness.
                // Here we pass through value and log the oracle check.
                let max_staleness = stage.params[0];
                msg!("Stage {}: Oracle check (max staleness: {}s)", idx, max_staleness);
                value
            }
        };

        execution.stage_outputs[idx] = new_value;
        execution.flowing_value = new_value;
        execution.current_stage += 1;

        // Check if pipeline is complete.
        if execution.current_stage == product.stage_count {
            execution.status = ExecutionStatus::Completed;
            msg!(
                "Pipeline COMPLETE. Input → {} stages → Output: {}",
                product.stage_count,
                new_value
            );
        }

        Ok(())
    }

    /// Cancel an active or halted execution.
    pub fn cancel_execution(ctx: Context<CancelExecution>) -> Result<()> {
        let execution = &mut ctx.accounts.execution;
        require!(
            execution.executor == ctx.accounts.executor.key(),
            FifteenError::Unauthorized
        );
        require!(
            execution.status == ExecutionStatus::Active
                || execution.status == ExecutionStatus::Halted,
            FifteenError::ExecutionNotActive
        );
        execution.status = ExecutionStatus::Cancelled;
        msg!("Execution cancelled at stage {}", execution.current_stage);
        Ok(())
    }
}

// =============================================================================
// Accounts
// =============================================================================

#[derive(Accounts)]
#[instruction(label: [u8; 32])]
pub struct CreateProduct<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + std::mem::size_of::<Product>(),
        seeds = [b"product", authority.key().as_ref(), &label],
        bump
    )]
    pub product: Account<'info, Product>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FreezeProduct<'info> {
    #[account(mut)]
    pub product: Account<'info, Product>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct BeginExecution<'info> {
    #[account(mut)]
    pub product: Account<'info, Product>,
    #[account(
        init,
        payer = executor,
        space = 8 + std::mem::size_of::<Execution>(),
        seeds = [
            b"execution",
            product.key().as_ref(),
            executor.key().as_ref(),
            &product.executions.to_le_bytes(),
        ],
        bump
    )]
    pub execution: Account<'info, Execution>,
    #[account(mut)]
    pub executor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CrankStage<'info> {
    pub product: Account<'info, Product>,
    #[account(
        mut,
        has_one = product,
    )]
    pub execution: Account<'info, Execution>,
    pub executor: Signer<'info>,
}

#[derive(Accounts)]
pub struct CancelExecution<'info> {
    #[account(
        mut,
        has_one = executor,
    )]
    pub execution: Account<'info, Execution>,
    pub executor: Signer<'info>,
}

// =============================================================================
// Errors
// =============================================================================

#[error_code]
pub enum FifteenError {
    #[msg("Pipeline must have 1-15 stages")]
    InvalidPipelineLength,
    #[msg("Adjacent stages cannot use the same primitive")]
    AdjacentDuplicatePrimitive,
    #[msg("Fee basis points must be 0-10000")]
    InvalidFeeParams,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Value must be > 0")]
    ZeroValue,
    #[msg("Execution is not active")]
    ExecutionNotActive,
    #[msg("Pipeline already complete")]
    PipelineComplete,
    #[msg("Swap output below minimum (slippage exceeded)")]
    SlippageExceeded,
    #[msg("Insufficient collateral for borrow")]
    InsufficientCollateral,
    #[msg("Split weights must be <= 10000 bps")]
    InvalidSplitWeights,
}

// =============================================================================
// Helpers
// =============================================================================

/// Calculate permutations: n! / (n-r)! — but here we just show how many
/// possible products exist for a pipeline of `n` stages drawn from 15 primitives.
fn permutation_count(n: u64) -> u64 {
    if n == 0 {
        return 1;
    }
    let mut result: u64 = 1;
    for i in (15 - n + 1)..=15 {
        result = result.saturating_mul(i);
    }
    result
}
