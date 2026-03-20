//! # Type Definitions for BattleQuest Contracts
//! 
//! This module defines all the data types used across BattleQuest smart contracts.

use soroban_sdk::{
    contracttype, Address, Bytes, Symbol, String, Vec, Map, u64, u128, i128, u32, i32, u8, bool, Env,
};

/// Character class enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CharacterClass {
    Warrior,
    Mage,
    Archer,
    Rogue,
    Healer,
}

/// Character rarity enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CharacterRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

/// Item type enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ItemType {
    Weapon,
    Armor,
    Consumable,
    QuestItem,
    Cosmetic,
}

/// Quest status enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestStatus {
    Available,
    InProgress,
    Completed,
    Failed,
    Expired,
}

/// Battle status enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BattleStatus {
    Waiting,
    InProgress,
    Completed,
    Draw,
    Cancelled,
}

/// Tournament status enumeration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TournamentStatus {
    Registration,
    InProgress,
    Completed,
    Cancelled,
}

/// Character information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Character {
    /// Unique character identifier
    pub id: Bytes,
    /// Character name
    pub name: String,
    /// Character class
    pub class: CharacterClass,
    /// Character level
    pub level: u32,
    /// Experience points
    pub experience: u64,
    /// Health points
    pub health: u32,
    /// Maximum health points
    pub max_health: u32,
    /// Attack power
    pub attack: u32,
    /// Defense power
    pub defense: u32,
    /// Speed stat
    pub speed: u32,
    /// Character rarity
    pub rarity: CharacterRarity,
    /// Owner address
    pub owner: Address,
    /// Creation timestamp
    pub created_at: u64,
    /// Last updated timestamp
    pub updated_at: u64,
    /// Equipped items
    pub equipped_items: Vec<Bytes>,
    /// Skills learned
    pub skills: Vec<Bytes>,
    /// Metadata hash
    pub metadata_hash: Bytes,
}

/// Quest information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Quest {
    /// Unique quest identifier
    pub id: Bytes,
    /// Quest title
    pub title: String,
    /// Quest description
    pub description: String,
    /// Quest difficulty (1-5)
    pub difficulty: u8,
    /// Required character level
    pub required_level: u32,
    /// Experience reward
    pub experience_reward: u64,
    /// Token reward
    pub token_reward: u128,
    /// Item rewards
    pub item_rewards: Vec<Bytes>,
    /// Quest status
    pub status: QuestStatus,
    /// Quest creator
    pub creator: Address,
    /// Creation timestamp
    pub created_at: u64,
    /// Expiration timestamp
    pub expires_at: u64,
    /// Completion requirements
    pub requirements: Vec<QuestRequirement>,
}

/// Quest requirement structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct QuestRequirement {
    /// Requirement type
    pub requirement_type: String,
    /// Required value
    pub value: u32,
    /// Description
    pub description: String,
}

/// Battle information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Battle {
    /// Unique battle identifier
    pub id: Bytes,
    /// Battle creator
    pub creator: Address,
    /// Opponent address
    pub opponent: Address,
    /// Battle status
    pub status: BattleStatus,
    /// Entry fee
    pub entry_fee: u128,
    /// Prize pool
    pub prize_pool: u128,
    /// Creator character
    pub creator_character: Bytes,
    /// Opponent character
    pub opponent_character: Bytes,
    /// Battle timestamp
    pub created_at: u64,
    /// Completion timestamp
    pub completed_at: Option<u64>,
    /// Battle result
    pub result: Option<BattleResult>,
    /// Battle logs
    pub battle_logs: Vec<BattleLog>,
}

/// Battle result structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct BattleResult {
    /// Winner address
    pub winner: Address,
    /// Loser address
    pub loser: Address,
    /// Winner character
    pub winner_character: Bytes,
    /// Loser character
    pub loser_character: Bytes,
    /// Experience gained
    pub experience_gained: u64,
    /// Tokens won
    pub tokens_won: u128,
    /// Battle duration
    pub duration: u64,
}

/// Battle log entry
#[contracttype]
#[derive(Clone, Debug)]
pub struct BattleLog {
    /// Log timestamp
    pub timestamp: u64,
    /// Action description
    pub action: String,
    /// Actor (character ID)
    pub actor: Bytes,
    /// Target (character ID or effect)
    pub target: Bytes,
    /// Damage dealt
    pub damage: Option<u32>,
    /// Effect applied
    pub effect: Option<String>,
}

/// Tournament information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Tournament {
    /// Unique tournament identifier
    pub id: Bytes,
    /// Tournament name
    pub name: String,
    /// Tournament description
    pub description: String,
    /// Tournament status
    pub status: TournamentStatus,
    /// Entry fee
    pub entry_fee: u128,
    /// Prize pool
    pub prize_pool: u128,
    /// Maximum participants
    pub max_participants: u32,
    /// Current participants
    pub participants: Vec<Address>,
    /// Tournament creator
    pub creator: Address,
    /// Registration start timestamp
    pub registration_start: u64,
    /// Registration end timestamp
    pub registration_end: u64,
    /// Tournament start timestamp
    pub tournament_start: u64,
    /// Tournament end timestamp
    pub tournament_end: Option<u64>,
    /// Winner address
    pub winner: Option<Address>,
    /// Prize distribution
    pub prize_distribution: Vec<PrizeDistribution>,
}

/// Prize distribution structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct PrizeDistribution {
    /// Position (1st, 2nd, 3rd, etc.)
    pub position: u32,
    /// Winner address
    pub winner: Address,
    /// Prize amount
    pub amount: u128,
    /// Prize type (tokens, items, etc.)
    pub prize_type: String,
}

/// Item information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Item {
    /// Unique item identifier
    pub id: Bytes,
    /// Item name
    pub name: String,
    /// Item type
    pub item_type: ItemType,
    /// Item rarity
    pub rarity: CharacterRarity,
    /// Item stats
    pub stats: ItemStats,
    /// Item description
    pub description: String,
    /// Current owner
    pub owner: Address,
    /// Creation timestamp
    pub created_at: u64,
    /// Metadata hash
    pub metadata_hash: Bytes,
    /// Is tradable
    pub tradable: bool,
    /// Is consumable
    pub consumable: bool,
}

/// Item statistics structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct ItemStats {
    /// Attack bonus
    pub attack_bonus: i32,
    /// Defense bonus
    pub defense_bonus: i32,
    /// Health bonus
    pub health_bonus: i32,
    /// Speed bonus
    pub speed_bonus: i32,
    /// Special effect
    pub special_effect: Option<String>,
}

/// Guild information structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Guild {
    /// Unique guild identifier
    pub id: Bytes,
    /// Guild name
    pub name: String,
    /// Guild description
    pub description: String,
    /// Guild leader
    pub leader: Address,
    /// Guild members
    pub members: Vec<Address>,
    /// Guild level
    pub level: u32,
    /// Guild experience
    pub experience: u64,
    /// Guild treasury
    pub treasury: u128,
    /// Creation timestamp
    pub created_at: u64,
    /// Member limit
    pub member_limit: u32,
    /// Is active
    pub active: bool,
}

/// Player profile structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct PlayerProfile {
    /// Player address
    pub address: Address,
    /// Player username
    pub username: String,
    /// Player level
    pub level: u32,
    /// Total experience
    pub total_experience: u64,
    /// Total battles won
    pub battles_won: u32,
    /// Total battles lost
    pub battles_lost: u32,
    /// Total quests completed
    pub quests_completed: u32,
    /// Current guild
    pub current_guild: Option<Bytes>,
    /// Reputation score
    pub reputation: i32,
    /// Registration timestamp
    pub registered_at: u64,
    /// Last active timestamp
    pub last_active: u64,
    /// Achievements unlocked
    pub achievements: Vec<Bytes>,
    /// Settings
    pub settings: PlayerSettings,
}

/// Player settings structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct PlayerSettings {
    /// Public profile visibility
    pub public_profile: bool,
    /// Allow battle requests
    pub allow_battle_requests: bool,
    /// Allow guild invitations
    pub allow_guild_invitations: bool,
    /// Notification preferences
    pub notifications: bool,
    /// Language preference
    pub language: String,
}

/// Achievement structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct Achievement {
    /// Unique achievement identifier
    pub id: Bytes,
    /// Achievement name
    pub name: String,
    /// Achievement description
    pub description: String,
    /// Achievement category
    pub category: String,
    /// Achievement requirements
    pub requirements: Vec<AchievementRequirement>,
    /// Reward tokens
    pub token_reward: u128,
    /// Reward items
    pub item_rewards: Vec<Bytes>,
    /// Achievement points
    pub points: u32,
    /// Is hidden achievement
    pub hidden: bool,
}

/// Achievement requirement structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct AchievementRequirement {
    /// Requirement type
    pub requirement_type: String,
    /// Required value
    pub value: u32,
    /// Description
    pub description: String,
}

/// Staking position structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct StakingPosition {
    /// Unique staking identifier
    pub id: Bytes,
    /// Staker address
    pub staker: Address,
    /// Staked token amount
    pub amount: u128,
    /// Staked character or item
    pub staked_asset: Bytes,
    /// Staking start timestamp
    pub start_time: u64,
    /// Staking duration (seconds)
    pub duration: u64,
    /// APY (basis points)
    pub apy: u32,
    /// Rewards earned
    pub rewards_earned: u128,
    /// Is active
    pub active: bool,
}

// Implementations for type conversions and validation
impl CharacterClass {
    /// Convert to string representation
    pub fn to_string(&self) -> String {
        match self {
            CharacterClass::Warrior => String::from_str(&"warrior"),
            CharacterClass::Mage => String::from_str(&"mage"),
            CharacterClass::Archer => String::from_str(&"archer"),
            CharacterClass::Rogue => String::from_str(&"rogue"),
            CharacterClass::Healer => String::from_str(&"healer"),
        }
    }
    
    /// Get class bonus multiplier
    pub fn get_bonus_multiplier(&self) -> u32 {
        match self {
            CharacterClass::Warrior => 120, // +20% attack
            CharacterClass::Mage => 110,    // +10% magic damage
            CharacterClass::Archer => 115,   // +15% speed
            CharacterClass::Rogue => 125,    // +25% critical chance
            CharacterClass::Healer => 105,   // +5% healing
        }
    }
}

impl CharacterRarity {
    /// Convert to numeric score
    pub fn to_score(&self) -> u8 {
        match self {
            CharacterRarity::Common => 1,
            CharacterRarity::Uncommon => 2,
            CharacterRarity::Rare => 3,
            CharacterRarity::Epic => 4,
            CharacterRarity::Legendary => 5,
        }
    }
    
    /// Get rarity color (for UI)
    pub fn get_color(&self) -> String {
        match self {
            CharacterRarity::Common => String::from_str(&"#808080"),    // Gray
            CharacterRarity::Uncommon => String::from_str(&"#008000"),  // Green
            CharacterRarity::Rare => String::from_str(&"#0000FF"),     // Blue
            CharacterRarity::Epic => String::from_str(&"#800080"),      // Purple
            CharacterRarity::Legendary => String::from_str(&"#FFD700"), // Gold
        }
    }
}

impl QuestStatus {
    /// Check if quest is active
    pub fn is_active(&self) -> bool {
        matches!(self, QuestStatus::Available | QuestStatus::InProgress)
    }
    
    /// Check if quest is completed
    pub fn is_completed(&self) -> bool {
        matches!(self, QuestStatus::Completed)
    }
}

impl BattleStatus {
    /// Check if battle is active
    pub fn is_active(&self) -> bool {
        matches!(self, BattleStatus::Waiting | BattleStatus::InProgress)
    }
    
    /// Check if battle is finished
    pub fn is_finished(&self) -> bool {
        matches!(self, BattleStatus::Completed | BattleStatus::Draw | BattleStatus::Cancelled)
    }
}
