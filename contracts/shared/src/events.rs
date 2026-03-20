//! # Event Definitions for BattleQuest Contracts
//! 
//! This module defines all event types emitted by BattleQuest smart contracts.

use soroban_sdk::{contractevent, Address, Bytes, Symbol, String, Vec, u64, u128, u32, u8};

/// Character created event
#[contractevent]
pub struct CharacterCreated {
    pub character_id: Bytes,
    pub owner: Address,
    pub name: String,
    pub character_class: u32,
    pub rarity: u32,
    pub level: u32,
    pub timestamp: u64,
}

/// Character leveled up event
#[contractevent]
pub struct CharacterLeveledUp {
    pub character_id: Bytes,
    pub owner: Address,
    pub old_level: u32,
    pub new_level: u32,
    pub timestamp: u64,
}

/// Character updated event
#[contractevent]
pub struct CharacterUpdated {
    pub character_id: Bytes,
    pub owner: Address,
    pub update_type: String,
    pub old_value: Bytes,
    pub new_value: Bytes,
    pub timestamp: u64,
}

/// Character transferred event
#[contractevent]
pub struct CharacterTransferred {
    pub character_id: Bytes,
    pub from: Address,
    pub to: Address,
    pub timestamp: u64,
}

/// Quest created event
#[contractevent]
pub struct QuestCreated {
    pub quest_id: Bytes,
    pub creator: Address,
    pub title: String,
    pub difficulty: u8,
    pub experience_reward: u64,
    pub token_reward: u128,
    pub timestamp: u64,
}

/// Quest accepted event
#[contractevent]
pub struct QuestAccepted {
    pub quest_id: Bytes,
    pub player: Address,
    pub character_id: Bytes,
    pub timestamp: u64,
}

/// Quest completed event
#[contractevent]
pub struct QuestCompleted {
    pub quest_id: Bytes,
    pub player: Address,
    pub character_id: Bytes,
    pub experience_gained: u64,
    pub tokens_earned: u128,
    pub items_earned: Vec<Bytes>,
    pub completion_time: u64,
    pub timestamp: u64,
}

/// Quest failed event
#[contractevent]
pub struct QuestFailed {
    pub quest_id: Bytes,
    pub player: Address,
    pub character_id: Bytes,
    pub failure_reason: String,
    pub timestamp: u64,
}

/// Battle created event
#[contractevent]
pub struct BattleCreated {
    pub battle_id: Bytes,
    pub creator: Address,
    pub opponent: Address,
    pub entry_fee: u128,
    pub prize_pool: u128,
    pub timestamp: u64,
}

/// Battle started event
#[contractevent]
pub struct BattleStarted {
    pub battle_id: Bytes,
    pub creator: Address,
    pub opponent: Address,
    pub creator_character: Bytes,
    pub opponent_character: Bytes,
    pub timestamp: u64,
}

/// Battle completed event
#[contractevent]
pub struct BattleCompleted {
    pub battle_id: Bytes,
    pub winner: Address,
    pub loser: Address,
    pub winner_character: Bytes,
    pub loser_character: Bytes,
    pub experience_gained: u64,
    pub tokens_won: u128,
    pub battle_duration: u64,
    pub timestamp: u64,
}

/// Tournament created event
#[contractevent]
pub struct TournamentCreated {
    pub tournament_id: Bytes,
    pub creator: Address,
    pub name: String,
    pub entry_fee: u128,
    pub max_participants: u32,
    pub registration_start: u64,
    pub registration_end: u64,
    pub timestamp: u64,
}

/// Tournament registration opened event
#[contractevent]
pub struct TournamentRegistrationOpened {
    pub tournament_id: Bytes,
    pub max_participants: u32,
    pub entry_fee: u128,
    pub timestamp: u64,
}

/// Player registered for tournament event
#[contractevent]
pub struct TournamentPlayerRegistered {
    pub tournament_id: Bytes,
    pub player: Address,
    pub character_id: Bytes,
    pub entry_fee_paid: u128,
    pub timestamp: u64,
}

/// Tournament started event
#[contractevent]
pub struct TournamentStarted {
    pub tournament_id: Bytes,
    pub participant_count: u32,
    pub prize_pool: u128,
    pub timestamp: u64,
}

/// Tournament completed event
#[contractevent]
pub struct TournamentCompleted {
    pub tournament_id: Bytes,
    pub winner: Address,
    pub winner_character: Bytes,
    pub prize_amount: u128,
    pub participant_count: u32,
    pub duration: u64,
    pub timestamp: u64,
}

/// Item minted event
#[contractevent]
pub struct ItemMinted {
    pub item_id: Bytes,
    pub owner: Address,
    pub item_type: u32,
    pub rarity: u32,
    pub name: String,
    pub timestamp: u64,
}

/// Item transferred event
#[contractevent]
pub struct ItemTransferred {
    pub item_id: Bytes,
    pub from: Address,
    pub to: Address,
    pub transfer_price: Option<u128>,
    pub timestamp: u64,
}

/// Item equipped event
#[contractevent]
pub struct ItemEquipped {
    pub item_id: Bytes,
    pub character_id: Bytes,
    pub owner: Address,
    pub equip_slot: String,
    pub timestamp: u64,
}

/// Item unequipped event
#[contractevent]
pub struct ItemUnequipped {
    pub item_id: Bytes,
    pub character_id: Bytes,
    pub owner: Address,
    pub unequip_slot: String,
    pub timestamp: u64,
}

/// Guild created event
#[contractevent]
pub struct GuildCreated {
    pub guild_id: Bytes,
    pub name: String,
    pub leader: Address,
    pub member_limit: u32,
    pub timestamp: u64,
}

/// Guild member joined event
#[contractevent]
pub struct GuildMemberJoined {
    pub guild_id: Bytes,
    pub member: Address,
    pub invited_by: Option<Address>,
    pub timestamp: u64,
}

/// Guild member left event
#[contractevent]
pub struct GuildMemberLeft {
    pub guild_id: Bytes,
    pub member: Address,
    pub leave_reason: String,
    pub timestamp: u64,
}

/// Guild level up event
#[contractevent]
pub struct GuildLeveledUp {
    pub guild_id: Bytes,
    pub old_level: u32,
    pub new_level: u32,
    pub experience_gained: u64,
    pub timestamp: u64,
}

/// Achievement unlocked event
#[contractevent]
pub struct AchievementUnlocked {
    pub player: Address,
    pub achievement_id: Bytes,
    pub achievement_name: String,
    pub reward_tokens: u128,
    pub reward_items: Vec<Bytes>,
    pub timestamp: u64,
}

/// Staking position created event
#[contractevent]
pub struct StakingPositionCreated {
    pub staking_id: Bytes,
    pub staker: Address,
    pub amount: u128,
    pub staked_asset: Bytes,
    pub duration: u64,
    pub apy: u32,
    pub timestamp: u64,
}

/// Staking rewards claimed event
#[contractevent]
pub struct StakingRewardsClaimed {
    pub staking_id: Bytes,
    pub staker: Address,
    pub rewards_claimed: u128,
    pub staking_duration: u64,
    pub timestamp: u64,
}

/// Tokens minted event
#[contractevent]
pub struct TokensMinted {
    pub to: Address,
    pub amount: u128,
    pub mint_reason: String,
    pub timestamp: u64,
}

/// Tokens burned event
#[contractevent]
pub struct TokensBurned {
    pub from: Address,
    pub amount: u128,
    pub burn_reason: String,
    pub timestamp: u64,
}

/// Tokens transferred event
#[contractevent]
pub struct TokensTransferred {
    pub from: Address,
    pub to: Address,
    pub amount: u128,
    pub transfer_reason: String,
    pub timestamp: u64,
}

/// NFT minted event
#[contractevent]
pub struct NFTMinted {
    pub token_id: u32,
    pub owner: Address,
    pub metadata_uri: String,
    pub royalty_recipient: Address,
    pub royalty_percentage: u32,
    pub timestamp: u64,
}

/// NFT transferred event
#[contractevent]
pub struct NFTTransferred {
    pub token_id: u32,
    pub from: Address,
    pub to: Address,
    pub sale_price: Option<u128>,
    pub royalty_paid: Option<u128>,
    pub timestamp: u64,
}

/// Player registered event
#[contractevent]
pub struct PlayerRegistered {
    pub player: Address,
    pub username: String,
    pub referral_code: Option<String>,
    pub timestamp: u64,
}

/// Player level up event
#[contractevent]
pub struct PlayerLeveledUp {
    pub player: Address,
    pub old_level: u32,
    pub new_level: u32,
    pub experience_gained: u64,
    pub timestamp: u64,
}

/// Battle action event
#[contractevent]
pub struct BattleAction {
    pub battle_id: Bytes,
    pub actor: Address,
    pub action: String,
    pub target: Address,
    pub damage: Option<u32>,
    pub effect: Option<String>,
    pub timestamp: u64,
}

/// Quest progress updated event
#[contractevent]
pub struct QuestProgressUpdated {
    pub quest_id: Bytes,
    pub player: Address,
    pub progress_percentage: u8,
    pub objectives_completed: Vec<String>,
    pub timestamp: u64,
}

/// Tournament round completed event
#[contractevent]
pub struct TournamentRoundCompleted {
    pub tournament_id: Bytes,
    pub round_number: u32,
    pub winners: Vec<Address>,
    pub eliminated: Vec<Address>,
    pub timestamp: u64,
}

/// Guild treasury updated event
#[contractevent]
pub struct GuildTreasuryUpdated {
    pub guild_id: Bytes,
    pub updated_by: Address,
    pub old_balance: u128,
    pub new_balance: u128,
    pub update_type: String,
    pub timestamp: u64,
}

/// Reward distributed event
#[contractevent]
pub struct RewardDistributed {
    pub recipient: Address,
    pub reward_type: String,
    pub amount: u128,
    pub distribution_reason: String,
    pub timestamp: u64,
}

/// Contract configuration updated event
#[contractevent]
pub struct ConfigurationUpdated {
    pub parameter: String,
    pub old_value: Bytes,
    pub new_value: Bytes,
    pub updated_by: Address,
    pub timestamp: u64,
}

/// Contract paused event
#[contractevent]
pub struct ContractPaused {
    pub paused_by: Address,
    pub reason: String,
    pub timestamp: u64,
}

/// Contract unpaused event
#[contractevent]
pub struct ContractUnpaused {
    pub unpaused_by: Address,
    pub reason: String,
    pub timestamp: u64,
}

/// Emergency action event
#[contractevent]
pub struct EmergencyAction {
    pub action_type: String,
    pub initiated_by: Address,
    pub reason: String,
    pub affected_addresses: Vec<Address>,
    pub timestamp: u64,
}

/// Market transaction event
#[contractevent]
pub struct MarketTransaction {
    pub transaction_id: Bytes,
    pub seller: Address,
    pub buyer: Address,
    pub asset_id: Bytes,
    pub asset_type: String,
    pub price: u128,
    pub fee_amount: u128,
    pub timestamp: u64,
}

/// Leaderboard updated event
#[contractevent]
pub struct LeaderboardUpdated {
    pub leaderboard_type: String,
    pub player: Address,
    pub score: u64,
    pub rank: u32,
    pub timestamp: u64,
}

/// Season started event
#[contractevent]
pub struct SeasonStarted {
    pub season_id: u32,
    pub season_name: String,
    pub start_time: u64,
    pub end_time: u64,
    pub special_rules: Vec<String>,
    pub timestamp: u64,
}

/// Season ended event
#[contractevent]
pub struct SeasonEnded {
    pub season_id: u32,
    pub final_standings: Vec<Address>,
    pub rewards_distributed: bool,
    pub timestamp: u64,
}
