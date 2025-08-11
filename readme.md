# Simple NFT Staking Program

A basic Solana NFT staking program built with Anchor framework that allows users to stake their NFTs and earn rewards based on staking duration.

## Features

- **Stake NFTs**: Lock your NFTs to start earning rewards
- **Unstake NFTs**: Unlock your NFTs and stop earning rewards  
- **Claim Rewards**: Claim accumulated rewards based on staking duration
- **Simple Reward System**: Fixed emission rate per second for all stakers

## Reward System

- **Emission Rate**: 1000 token units per second
- **Reward Calculation**: `emission_per_second × (current_timestamp - last_claimed_timestamp)`
- **No Minimum Staking Period**: Rewards start accumulating immediately upon staking
- **Continuous Rewards**: Rewards accumulate continuously while staked

## How to Use

### Prerequisites

1. Install Solana CLI (1.18.23): https://docs.solana.com/de/cli/install-solana-cli-tools
2. Install Anchor (0.30.1): https://www.anchor-lang.com/docs/installation
3. Install Node.js and Yarn

### Setup and Deployment

1. Clone this repository
2. Install dependencies: `yarn install`
3. Build the program: `anchor build`
4. Copy the program ID from `anchor keys list` and update it in:
   - `programs/nft-staking/src/lib.rs`
   - `Anchor.toml`
5. Deploy: `anchor deploy`

### Usage

#### Stake an NFT
```typescript
await program.methods
  .stake({ freezePluginExists: false })
  .accounts({
    authority: wallet.publicKey,
    stake: stakePda,
    collection: collectionAddress,
    asset: nftMint,
    mplCore: mplCoreProgramId,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

#### Claim Rewards
```typescript
await program.methods
  .claim({ claimTimestamp: 0 })
  .accounts({
    authority: wallet.publicKey,
    stake: stakePda,
    collection: collectionAddress,
    rewardMint: rewardTokenMint,
    rewardVault: rewardVault,
    userRewardVault: userRewardAccount,
    tokenProgram: TOKEN_PROGRAM_ID,
  })
  .rpc();
```

#### Unstake an NFT
```typescript
await program.methods
  .unstake()
  .accounts({
    authority: wallet.publicKey,
    stake: stakePda,
    collection: collectionAddress,
    asset: nftMint,
    mplCore: mplCoreProgramId,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

## Architecture

- **Stake Account**: Stores staking information for each staked NFT
- **Reward Calculation**: Simple linear accumulation based on time staked
- **MPL Core Integration**: Uses Metaplex Core for NFT management and freezing

## Security

- NFTs are frozen while staked to prevent transfers
- Only the staker can unstake their own NFTs
- Reward calculations are based on on-chain timestamps

## License

MIT License
