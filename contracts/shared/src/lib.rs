//! # BattleQuest Shared Library
//! 
//! This library provides shared types, errors, events, and utilities
//! used across all BattleQuest smart contracts.

pub mod types;
pub mod errors;
pub mod events;
pub mod utils;
pub mod constants;

// Re-export commonly used items
pub use types::*;
pub use errors::*;
pub use events::*;
pub use constants::*;

use soroban_sdk::{contracttype, Address, Bytes, Env, Symbol};

/// Contract state structure for shared functionality
#[contracttype]
pub struct ContractState {
    /// Contract administrator
    pub admin: Address,
    /// Contract paused status
    pub paused: bool,
    /// Configuration settings
    pub config: GameConfig,
}

/// Game configuration structure
#[contracttype]
pub struct GameConfig {
    /// Minimum stake amount for tournaments
    pub min_tournament_stake: u128,
    /// Maximum character level
    pub max_character_level: u32,
    /// Quest reward multiplier
    pub quest_reward_multiplier: u32,
    /// NFT royalty percentage (basis points)
    pub nft_royalty_percentage: u32,
    /// Battle entry fee
    pub battle_entry_fee: u128,
}

impl ContractState {
    /// Create new contract state
    pub fn new(admin: Address) -> Self {
        Self {
            admin,
            paused: false,
            config: GameConfig {
                min_tournament_stake: 10000000, // 0.001 XLM
                max_character_level: 100,
                quest_reward_multiplier: 100, // 1x
                nft_royalty_percentage: 250, // 2.5%
                battle_entry_fee: 5000000, // 0.0005 XLM
            },
        }
    }
}

impl GameConfig {
    /// Validate configuration values
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.min_tournament_stake == 0 {
            return Err(ContractError::InvalidConfiguration);
        }
        if self.max_character_level == 0 {
            return Err(ContractError::InvalidConfiguration);
        }
        if self.quest_reward_multiplier == 0 {
            return Err(ContractError::InvalidConfiguration);
        }
        if self.nft_royalty_percentage > 1000 { // 10%
            return Err(ContractError::InvalidConfiguration);
        }
        Ok(())
    }
}

/// Utility functions for contract operations
pub mod utils {
    use super::*;
    use soroban_sdk::{Env, Address, Bytes};

    /// Calculate quest rewards based on difficulty and player level
    pub fn calculate_quest_reward(base_reward: u128, difficulty: u8, player_level: u32, multiplier: u32) -> u128 {
        let difficulty_bonus = match difficulty {
            1 => 100,    // Easy
            2 => 150,    // Medium
            3 => 200,    // Hard
            4 => 300,    // Expert
            5 => 500,    // Legendary
            _ => 100,
        };
        
        let level_bonus = 100 + (player_level / 10) * 20; // 20% bonus per 10 levels
        
        base_reward * u128::from(difficulty_bonus) * u128::from(level_bonus) * u128::from(multiplier) / 10000
    }

    /// Calculate battle rewards
    pub fn calculate_battle_reward(base_reward: u128, winner_level: u32, loser_level: u32) -> u128 {
        let level_difference = if winner_level > loser_level {
            winner_level - loser_level
        } else {
            0
        };
        
        let level_multiplier = 100 + level_difference * 10; // 10% bonus per level difference
        base_reward * u128::from(level_multiplier) / 100
    }

    /// Validate address format
    pub fn validate_address(address: &Address) -> bool {
        !address.is_zero()
    }

    /// Generate unique ID using timestamp and random bytes
    pub fn generate_unique_id(env: &Env, prefix: &Symbol) -> Bytes {
        let timestamp = env.ledger().timestamp();
        let random_bytes = env.prng().gen::<[u8; 16]>();
        let mut id_bytes = prefix.to_bytes();
        id_bytes.extend_from_slice(&timestamp.to_be_bytes());
        id_bytes.extend_from_slice(&random_bytes);
        Bytes::from_slice(&id_bytes)
    }

    /// Check if contract is paused
    pub fn is_paused(env: &Env) -> bool {
        let state: ContractState = env.storage().instance().get(&Symbol::new(&env, "STATE")).unwrap();
        state.paused
    }

    /// Calculate tournament prize pool
    pub fn calculate_tournament_prize(entry_fee: u128, participant_count: u32, house_edge: u32) -> u128 {
        let total_pool = entry_fee * u128::from(participant_count);
        let house_cut = total_pool * u128::from(house_edge) / 10000;
        total_pool - house_cut
    }
}

/// Constants used across contracts
pub mod constants {
    use soroban_sdk::Symbol;

    /// Storage keys
    pub const STATE_KEY: Symbol = Symbol::new(&"STATE");
    pub const ADMIN_KEY: Symbol = Symbol::new(&"ADMIN");
    pub const CONFIG_KEY: Symbol = Symbol::new(&"CONFIG");

    /// Game constants
    pub const MIN_CHARACTER_LEVEL: u32 = 1;
    pub const MAX_CHARACTER_LEVEL: u32 = 100;
    pub const MIN_QUEST_DIFFICULTY: u8 = 1;
    pub const MAX_QUEST_DIFFICULTY: u8 = 5;
    pub const DEFAULT_TOURNAMENT_PARTICIPANTS: u32 = 8;
    pub const MAX_TOURNAMENT_PARTICIPANTS: u32 = 64;

    /// Fee constants (basis points)
    pub const MIN_FEE_PERCENTAGE: u32 = 0;
    pub const MAX_FEE_PERCENTAGE: u32 = 1000; // 10%
    pub const DEFAULT_NFT_ROYALTY: u32 = 250; // 2.5%
    pub const DEFAULT_TOURNAMENT_HOUSE_EDGE: u32 = 500; // 5%

    /// Token amounts (in stroops)
    pub const MIN_STAKE_AMOUNT: u128 = 1000000; // 0.001 XLM
    pub const DEFAULT_STAKE_AMOUNT: u128 = 10000000; // 0.01 XLM
    pub const MAX_STAKE_AMOUNT: u128 = 10000000000; // 100 XLM

    /// Quest rewards (in stroops)
    pub const MIN_QUEST_REWARD: u128 = 1000000; // 0.001 XLM
    pub const MAX_QUEST_REWARD: u128 = 100000000; // 0.01 XLM

    /// Battle rewards (in stroops)
    pub const MIN_BATTLE_REWARD: u128 = 500000; // 0.0005 XLM
    pub const MAX_BATTLE_REWARD: u128 = 50000000; // 0.005 XLM
}
