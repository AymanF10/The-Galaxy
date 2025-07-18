# DeFi Strategy Vault Platform

A Solana-based platform for managing risk-categorized DeFi strategy vaults. Users can deposit tokens into strategies with different risk profiles, and admins can manage these strategies.

## Features

- **Risk-Based Strategies**: Create vaults with different risk levels (conservative, moderate, aggressive)
- **Token Deposits**: Users can deposit and withdraw tokens from strategy vaults
- **Admin Controls**: Admin-only functions for platform management and strategy creation
- **Security Focus**: Comprehensive error handling and secure account management

## Architecture

The project follows a modular architecture with clear separation of concerns:

- **State Management**: Structured account types for storing on-chain data
- **Instructions**: Well-defined instructions for user and admin interactions
- **Security**: Access control and state protection mechanisms

### Program Structure

![Program Structure](https://mermaid.ink/img/pako:eNp1ksFugzAMhl_F8mkS6gvkUKmHHSa12-XSy8YhgdJoEKMkVFXVdy9JWdWtW3Ow_X_-bSs-C2UNikyYrUVxgY-Dh8YgwU5ZR_DhsNlBjd5ZCR-wnYDXGmyDgZCxPcGpB0_Qo_MILTqPYJVDQnAIyqKFRlkJGqHqLFUgWvLgdpQkTVFKVEgSjRrPGKxGCZIiTZEkOXQUHT0LpWwPzuPQkZNQo5XQdR4lSHQSJMoTfFNWQkNRgkYnQWLQdxLEGR_zZZYvnvL5fJmv5_PVKs_X2WK5fMxWy-VqtVjkq-wh-5vdZPdZ_jP7PzPbYVDNjfpv9sBuVN3Qm6Jb1Lfqm-pKfVdXqitVN6rrm_4XqBLzJQ?type=png)

## Program Flows

### Initialization Flow

![Initialization Flow](https://mermaid.ink/img/pako:eNp9kc9OwzAMxl8l8mmT1r7ADoiDkJA4cOGyS9OYNVqTKHEZQuq7k7ZMQmPbyfb3-_zH9lkZtCRyaQ-I8gKfg4fWEsFeO0_w6bE9QIPBOwVfsJuBNwZcS4GQdT3BaQBPMKAPCC0FjxAMBUJwCNqhg1Y7BQahPjiuQHYUwO8pSdqykqiRJFoMnjE4gxIURZoiSfLoKTp6FirlBvABh568hAadgr73KEFiUCBRneCbdhJaihIMBgUSo76TIM74WCyLYvWUz-fLYjNfrzdFsckWy-VjVi-X6_Vqka-zh-xvdpPdZ_nP7P_MbIdBtTfqv9kDu1F1Q2-K7lDfqm-qK_VdXamuVN2orn_6X5Ib6Hs?type=png)

### Strategy Creation Flow

![Strategy Creation Flow](https://mermaid.ink/img/pako:eNp1kc1OwzAQhF9l5VMvVd4gB4QOCAmJAxcuPqydrWvVsS3_ICHUd8d2oAKq9mTvfDM72h2UQUsiF-aAKM_w2XtoDBHstPUEHx6bPdTorVHwBdsJeK3BNuQJGdsRnHrwBD06h9CicwhGoyeEHoI26KBWRoJGqDpDFYiGHNgdJUlTlBIVkkStwTEGq1GCpEhTJEkOHUVHz0Ip04G16HtyEmp0ErrOoQSJToJEeYJvykio6VKCQV-BRKnvJIgzPubLLF885fP5Ml_P5-tVnq-zxXL5mK2Wy9VqscjX2UP2N7vJ7rP8Z_Z_ZrbDoJob9d_sgd2ouqE3Rbeob9U31ZX6rq5UV6puVNc3_S-UROPW?type=png)

### User Deposit Flow

![User Deposit Flow](https://mermaid.ink/img/pako:eNqFksFugzAMhl_F8mkS6gvkMKmHHSa12-XSy8YhgdJoEKMkVFXVdy9JWdWtW3Ow_X_-bSs-C2UNikyYrUVxgY-Dh8YgwU5ZR_DhsNlBjd5ZCR-wnYDXGmyDgZCxPcGpB0_Qo_MILTqPYJVDQnAIyqKFRlkJGqHqLFUgWvLgdpQkTVFKVEgSjRrPGKxGCZIiTZEkOXQUHT0LpWwPzuPQkZNQo5XQdR4lSHQSJMoTfFNWQkNRgkYnQWLQdxLEGR_zZZYvnvL5fJmv5_PVKs_X2WK5fMxWy-VqtVjkq-wh-5vdZPdZ_jP7PzPbYVDNjfpv9sBuVN3Qm6Jb1Lfqm-pKfVdXqitVN6rrm_4XqBLzJQ?type=png)

### User Withdrawal Flow

![User Withdrawal Flow](https://mermaid.ink/img/pako:eNqFUsFugzAM_RXLJ0CoP5DDpB522NRul0svG4cESqNBjJJQVdXePSRlVbdu9cH2e_ZzrPgslDUoMmG2FsUFPg4eGoMEO2UdwYfDZgc1emclfMB2Al5rsA0GQsb2BKcePEGPziO06DyCVQ4JwSEoixYaZSVohKqzVIFoyYPbUZI0RSlRIUk0ajxjsBolSIo0RZLk0FF09CyUsj04j0NHTkKNVkLXeZQg0UmQKE_wTVkJDUUJGp0EiUHfSRBnfMyXWb54yufzZb6ez1erPF9ni-XyMVstl6vVYpGvsofsd3aT3Wf5z-z_zGyHQTU36r_ZA7tRdUNvim5R36pvqiv1XV2prlTdqK5v+l-oEvMl?type=png)

## Getting Started

### Prerequisites

- Solana CLI (v1.14.19+ recommended)
- Anchor Framework (v0.31.1+)
- Node.js and yarn/npm

### Installation

1. Clone the repository
2. Install dependencies:
   ```bash
   yarn install
   ```
3. Build the program:
   ```bash
   anchor build
   ```

### Testing

Run the test suite:
```bash
anchor test
```

## Usage

### Creating a Strategy

```typescript
await program.methods
  .createStrategy(riskLevel)
  .accounts({
    admin: adminWallet.publicKey,
    admins: adminsPDA,
    globalConfig: globalConfigPDA,
    depositTokenMint: tokenMint,
    strategyVault: strategyVaultPDA,
    // ... other accounts
  })
  .rpc();
```

### Depositing Tokens

```typescript
await program.methods
  .userDeposit(riskLevel, new BN(amount))
  .accounts({
    depositor: userWallet.publicKey,
    depositToken: tokenMint,
    depositorTokenAccount: userTokenAccount,
    // ... other accounts
  })
  .rpc();
```

### Withdrawing Tokens

```typescript
await program.methods
  .userWithdraw(riskLevel, new BN(amount))
  .accounts({
    depositor: userWallet.publicKey,
    depositToken: tokenMint,
    depositorTokenAccount: userTokenAccount,
    // ... other accounts
  })
  .rpc();
```

## Future Extensions

![Future Extensions](https://mermaid.ink/img/pako:eNp9ksFugzAMhl_F8mkS6gvkMKmHTZPa7XLpZeOQQGk0iFESqqrau5ekrOrWrT7Y_j__thWfhbIGRSbM1qK4wMfBQ2OQYKesI_hw2OygRu-shA_YTsBrDbbBQMjYnuDUgyfocRrQovMIVjkkBIegLFpolJWgEarOUgWiJQ9uR0nSFKVEhSTRqPGMwWqUICnSFEmSQ0fR0bNQyvbgPA4dOQk1Wgld51GCRCdBojzBN2UlNBQlaHQSJAZ9J0Gc8TFfZvniKZ_Pl_l6Pl-t8nydLZbLx2y1XK5Wi0W-yh6yv9lNdp_lP7P_M7MdBtXcqP9mD-xG1Q29KbpFfau-qa7Ud3WlulJ1o7q+6X8BqBLzJQ?type=png)

- **Jupiter Swap Integration**: Add functionality to execute token swaps via Jupiter
- **Performance Tracking**: Add metrics to track strategy performance over time
- **Multi-token Strategies**: Extend strategies to support multiple token types

## License

ISC
