# 15!

### One contract. Fifteen primitives. 1,307,674,368,000 possible financial instruments.

```
 ___  ____  _  _ 
/  _\/  __\/ \/ \
|  / |  __\| || |
\_/  \_/   \_/\_/  = 1,307,674,368,000
```

**Token:** [`WTGW6vewXokK26ogLf1qU2qiLU5tzxqoftvSbr12T15`](https://solscan.io/token/WTGW6vewXokK26ogLf1qU2qiLU5tzxqoftvSbr12T15)
**Decimals:** 6
**Total Supply:** 1,307,674,368,000 (15!)

---

## The Thesis

There are over **2 million** monthly active Rust developers and about **4,000** monthly active Solana developers.

People hear that and think it's bearish. It's not.

**15! is basically infinity.**

On-chain contracts are supposed to be **bullet-proof legos**. We don't need a million devs writing a million contracts. We need a small, perfected set of immutable primitives that compose into an infinite number of products.

The number of useful *unique* smart contracts is in the single digits. The number of useful *variations* is in the triple digits at most. But the number of useful *compositions*? That's where 15! comes in.

The pitch to the 2 million Rust devs isn't "come write a whole bunch of code to maintain." It's:

> **Help optimize the set of primitives that all of future finance can be built on.**

---

## The 15 Primitives

| # | Primitive | What it does |
|---|-----------|-------------|
| 0 | **Transfer** | Move tokens from A to B |
| 1 | **Swap** | Exchange token X for token Y via AMM |
| 2 | **Lend** | Deposit into a lending pool |
| 3 | **Borrow** | Take a loan against collateral |
| 4 | **Stake** | Lock tokens for yield or governance |
| 5 | **Unstake** | Withdraw staked tokens |
| 6 | **Split** | Divide flow into weighted streams |
| 7 | **Merge** | Combine multiple streams into one |
| 8 | **Gate** | Conditional pass/fail (time, balance, price) |
| 9 | **Fee** | Extract a basis-point fee to a recipient |
| 10 | **Mint** | Create synthetic or wrapped tokens |
| 11 | **Burn** | Destroy synthetic or wrapped tokens |
| 12 | **Escrow** | Time-locked or condition-locked hold |
| 13 | **Auction** | Price discovery via dutch/english auction |
| 14 | **Oracle** | Fetch and attest external price data |

---

## How It Works

A **Product** is an ordered pipeline of primitives. Value flows through each stage sequentially — like Unix pipes for money.

```
Input (1000 USDC)
  → [Swap] USDC → SOL
  → [Stake] SOL for 30 days  
  → [Gate] Wait until unlock
  → [Fee] 50bps protocol fee
  → [Transfer] To recipient
Output (SOL minus fees)
```

That's 5 primitives. Pick any 5 from 15 in any order = **15 x 14 x 13 x 12 x 11 = 360,360** unique products from one selection alone.

Use all 15? **1,307,674,368,000** permutations.

### Example Products Built From Primitives

| Product | Pipeline |
|---------|----------|
| **Dollar-Cost Average** | `Gate(time) → Transfer → Swap → Transfer` |
| **Collateralized Loan** | `Transfer → Lend → Borrow → Gate(balance) → Transfer` |
| **Yield Splitter** | `Stake → Split(70/30) → Transfer(treasury) + Transfer(user)` |
| **Dutch Auction Sale** | `Mint → Auction → Fee(100bps) → Transfer` |
| **Conditional Escrow** | `Transfer → Escrow(time) → Gate(oracle_price) → Swap → Transfer` |
| **Leveraged Staking** | `Transfer → Lend → Borrow → Swap → Stake → Fee` |
| **Synthetic Asset** | `Oracle → Gate(price) → Mint → Transfer` |
| **Auto-Compound** | `Unstake → Swap → Stake` |

---

## Architecture

```
                    ┌─────────────────────┐
                    │   15! Program       │
                    │   (One Contract)    │
                    └──────────┬──────────┘
                               │
              ┌────────────────┼────────────────┐
              │                │                │
        ┌─────┴─────┐   ┌─────┴─────┐   ┌─────┴─────┐
        │  Product   │   │  Product   │   │  Product   │
        │  Pipeline  │   │  Pipeline  │   │  Pipeline  │
        │            │   │            │   │            │
        │ [Swap]     │   │ [Lend]     │   │ [Oracle]   │
        │ [Fee]      │   │ [Borrow]   │   │ [Gate]     │
        │ [Transfer] │   │ [Gate]     │   │ [Mint]     │
        │            │   │ [Swap]     │   │ [Auction]  │
        └────────────┘   │ [Stake]    │   │ [Fee]      │
                         └────────────┘   │ [Transfer] │
                                          └────────────┘
```

Products are **defined once** as on-chain pipeline configurations, then **executed many times**. Freeze a product to make it permanently immutable — a trustless, composable building block that anyone can invoke forever.

---

## Build

```bash
anchor build
```

## Test

```bash
anchor test
```

---

## The Math

| Stages | Possible Products (P(15,n)) |
|--------|---------------------------|
| 1 | 15 |
| 2 | 210 |
| 3 | 2,730 |
| 4 | 32,760 |
| 5 | 360,360 |
| 6 | 3,603,600 |
| 7 | 32,432,400 |
| 8 | 259,459,200 |
| ... | ... |
| 15 | **1,307,674,368,000** |

---

## Philosophy

The future of finance doesn't need more code. It needs **better primitives**.

Every Rust developer who optimizes one of these 15 operations makes every product built on top of them better. That's not a 1:1 contribution — it's multiplicative across all 1.3 trillion possible compositions.

**15! is not a limitation. It's a design space.**

---

*Built on Solana. Written in Rust. Composed infinitely.*
