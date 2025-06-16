/// This is the core instruction called by the off-chain Execution Bot
/// It will perform the atomic 2-leg swap, pulling capital from the StrategyVault and executing the trades via CPIs to the target DEXs
/// The arbitrage execution captures price differences between markets for profit generation