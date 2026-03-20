//! # Error Definitions for BattleQuest Contracts
//! 
//! This module defines all error types used across BattleQuest smart contracts.

use soroban_sdk::{contracterror, Address, Symbol};

/// Contract error types
#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractError {
    /// General errors
    Unauthorized = 1000,
    InvalidInput = 1001,
    NotFound = 1002,
    AlreadyExists = 1003,
    InsufficientBalance = 1004,
    InsufficientAllowance = 1005,
    Overflow = 1006,
    Underflow = 1007,
    DivisionByZero = 1008,
    
    /// State errors
    ContractPaused = 2000,
    ContractNotPaused = 2001,
    InvalidState = 2002,
    StateTransitionNotAllowed = 2003,
    
    /// Configuration errors
    InvalidConfiguration = 3000,
    ConfigurationLocked = 3001,
    InvalidParameter = 3002,
    
    /// Access control errors
    AccessDenied = 4000,
    InvalidAddress = 4001,
    AddressBlacklisted = 4002,
    NotRegistered = 4003,
    AlreadyRegistered = 4004,
    
    /// Character errors
    CharacterNotFound = 5000,
    InvalidCharacterLevel = 5001,
    CharacterNotOwned = 5002,
    CharacterAlreadyExists = 5003,
    InvalidCharacterClass = 5004,
    CharacterDead = 5005,
    InsufficientCharacterStats = 5006,
    
    /// Quest errors
    QuestNotFound = 6000,
    QuestNotAvailable = 6001,
    QuestAlreadyCompleted = 6002,
    QuestExpired = 6003,
    InsufficientQuestRequirements = 6004,
    InvalidQuestDifficulty = 6005,
    QuestNotInProgress = 6006,
    
    /// Battle errors
    BattleNotFound = 7000,
    BattleNotAvailable = 7001,
    BattleAlreadyCompleted = 7002,
    InvalidBattleOpponent = 7003,
    InsufficientBattleEntry = 7004,
    BattleInProgress = 7005,
    InvalidBattleResult = 7006,
    BattleTimeout = 7007,
    
    /// Tournament errors
    TournamentNotFound = 8000,
    TournamentNotActive = 8001,
    TournamentAlreadyStarted = 8002,
    TournamentFull = 8003,
    InsufficientTournamentEntry = 8004,
    TournamentRegistrationClosed = 8005,
    InvalidTournamentFormat = 8006,
    TournamentNotCompleted = 8007,
    
    /// Item errors
    ItemNotFound = 9000,
    ItemNotOwned = 9001,
    ItemNotTradable = 9002,
    ItemAlreadyEquipped = 9003,
    InvalidItemType = 9004,
    InsufficientItemStats = 9005,
    ItemExpired = 9006,
    
    /// Guild errors
    GuildNotFound = 10000,
    GuildNotActive = 10001,
    GuildAlreadyExists = 10002,
    GuildMemberLimit = 10003,
    NotGuildMember = 10004,
    GuildPermissionDenied = 10005,
    GuildLeaderRequired = 10006,
    GuildAlreadyMember = 10007,
    
    /// Achievement errors
    AchievementNotFound = 11000,
    AchievementAlreadyUnlocked = 11001,
    InsufficientAchievementRequirements = 11002,
    InvalidAchievementCategory = 11003,
    
    /// Staking errors
    StakingPositionNotFound = 12000,
    StakingPositionActive = 12001,
    StakingPositionExpired = 12002,
    InsufficientStakingAmount = 12003,
    InvalidStakingDuration = 12004,
    StakingPositionAlreadyExists = 12005,
    
    /// NFT errors
    NFTNotFound = 13000,
    NFTNotOwned = 13001,
    NFTAlreadyMinted = 13002,
    InvalidNFTMetadata = 13003,
    NFTTransferLocked = 13004,
    InsufficientNFTRoyalty = 13005,
    
    /// Token errors
    TokenNotFound = 14000,
    InvalidTokenAmount = 14001,
    TokenTransferFailed = 14002,
    InsufficientTokenBalance = 14003,
    TokenMintFailed = 14004,
    TokenBurnFailed = 14005,
    
    /// System errors
    InternalError = 15000,
    NetworkError = 15001,
    TemporarilyUnavailable = 15002,
    RateLimitExceeded = 15003,
    MaintenanceMode = 15004,
    
    /// Validation errors
    InvalidSignature = 16000,
    InvalidNonce = 16001,
    InvalidTimestamp = 16002,
    InvalidHash = 16003,
    ValidationFailed = 16004,
    
    /// Economic errors
    SlashingConditionMet = 17000,
    LiquidationTriggered = 17001,
    InsufficientCollateral = 17002,
    PriceOracleError = 17003,
    MarketConditionError = 17004,
}

/// Result type for contract operations
pub type ContractResult<T> = Result<T, ContractError>;

/// Error messages for debugging
impl ContractError {
    /// Get error message
    pub fn message(&self) -> &str {
        match self {
            ContractError::Unauthorized => "Unauthorized access",
            ContractError::InvalidInput => "Invalid input provided",
            ContractError::NotFound => "Resource not found",
            ContractError::AlreadyExists => "Resource already exists",
            ContractError::InsufficientBalance => "Insufficient balance",
            ContractError::InsufficientAllowance => "Insufficient allowance",
            ContractError::Overflow => "Arithmetic overflow",
            ContractError::Underflow => "Arithmetic underflow",
            ContractError::DivisionByZero => "Division by zero",
            
            ContractError::ContractPaused => "Contract is paused",
            ContractError::ContractNotPaused => "Contract is not paused",
            ContractError::InvalidState => "Invalid contract state",
            ContractError::StateTransitionNotAllowed => "State transition not allowed",
            
            ContractError::InvalidConfiguration => "Invalid configuration",
            ContractError::ConfigurationLocked => "Configuration is locked",
            ContractError::InvalidParameter => "Invalid parameter",
            
            ContractError::AccessDenied => "Access denied",
            ContractError::InvalidAddress => "Invalid address",
            ContractError::AddressBlacklisted => "Address is blacklisted",
            ContractError::NotRegistered => "Not registered",
            ContractError::AlreadyRegistered => "Already registered",
            
            ContractError::CharacterNotFound => "Character not found",
            ContractError::InvalidCharacterLevel => "Invalid character level",
            ContractError::CharacterNotOwned => "Character not owned",
            ContractError::CharacterAlreadyExists => "Character already exists",
            ContractError::InvalidCharacterClass => "Invalid character class",
            ContractError::CharacterDead => "Character is dead",
            ContractError::InsufficientCharacterStats => "Insufficient character stats",
            
            ContractError::QuestNotFound => "Quest not found",
            ContractError::QuestNotAvailable => "Quest not available",
            ContractError::QuestAlreadyCompleted => "Quest already completed",
            ContractError::QuestExpired => "Quest has expired",
            ContractError::InsufficientQuestRequirements => "Insufficient quest requirements",
            ContractError::InvalidQuestDifficulty => "Invalid quest difficulty",
            ContractError::QuestNotInProgress => "Quest not in progress",
            
            ContractError::BattleNotFound => "Battle not found",
            ContractError::BattleNotAvailable => "Battle not available",
            ContractError::BattleAlreadyCompleted => "Battle already completed",
            ContractError::InvalidBattleOpponent => "Invalid battle opponent",
            ContractError::InsufficientBattleEntry => "Insufficient battle entry fee",
            ContractError::BattleInProgress => "Battle is in progress",
            ContractError::InvalidBattleResult => "Invalid battle result",
            ContractError::BattleTimeout => "Battle timeout",
            
            ContractError::TournamentNotFound => "Tournament not found",
            ContractError::TournamentNotActive => "Tournament is not active",
            ContractError::TournamentAlreadyStarted => "Tournament has already started",
            ContractError::TournamentFull => "Tournament is full",
            ContractError::InsufficientTournamentEntry => "Insufficient tournament entry fee",
            ContractError::TournamentRegistrationClosed => "Tournament registration is closed",
            ContractError::InvalidTournamentFormat => "Invalid tournament format",
            ContractError::TournamentNotCompleted => "Tournament is not completed",
            
            ContractError::ItemNotFound => "Item not found",
            ContractError::ItemNotOwned => "Item not owned",
            ContractError::ItemNotTradable => "Item is not tradable",
            ContractError::ItemAlreadyEquipped => "Item already equipped",
            ContractError::InvalidItemType => "Invalid item type",
            ContractError::InsufficientItemStats => "Insufficient item stats",
            ContractError::ItemExpired => "Item has expired",
            
            ContractError::GuildNotFound => "Guild not found",
            ContractError::GuildNotActive => "Guild is not active",
            ContractError::GuildAlreadyExists => "Guild already exists",
            ContractError::GuildMemberLimit => "Guild member limit reached",
            ContractError::NotGuildMember => "Not a guild member",
            ContractError::GuildPermissionDenied => "Guild permission denied",
            ContractError::GuildLeaderRequired => "Guild leader permission required",
            ContractError::GuildAlreadyMember => "Already a guild member",
            
            ContractError::AchievementNotFound => "Achievement not found",
            ContractError::AchievementAlreadyUnlocked => "Achievement already unlocked",
            ContractError::InsufficientAchievementRequirements => "Insufficient achievement requirements",
            ContractError::InvalidAchievementCategory => "Invalid achievement category",
            
            ContractError::StakingPositionNotFound => "Staking position not found",
            ContractError::StakingPositionActive => "Staking position is still active",
            ContractError::StakingPositionExpired => "Staking position has expired",
            ContractError::InsufficientStakingAmount => "Insufficient staking amount",
            ContractError::InvalidStakingDuration => "Invalid staking duration",
            ContractError::StakingPositionAlreadyExists => "Staking position already exists",
            
            ContractError::NFTNotFound => "NFT not found",
            ContractError::NFTNotOwned => "NFT not owned",
            ContractError::NFTAlreadyMinted => "NFT already minted",
            ContractError::InvalidNFTMetadata => "Invalid NFT metadata",
            ContractError::NFTTransferLocked => "NFT transfer is locked",
            ContractError::InsufficientNFTRoyalty => "Insufficient NFT royalty",
            
            ContractError::TokenNotFound => "Token not found",
            ContractError::InvalidTokenAmount => "Invalid token amount",
            ContractError::TokenTransferFailed => "Token transfer failed",
            ContractError::InsufficientTokenBalance => "Insufficient token balance",
            ContractError::TokenMintFailed => "Token minting failed",
            ContractError::TokenBurnFailed => "Token burning failed",
            
            ContractError::InternalError => "Internal error",
            ContractError::NetworkError => "Network error",
            ContractError::TemporarilyUnavailable => "Temporarily unavailable",
            ContractError::RateLimitExceeded => "Rate limit exceeded",
            ContractError::MaintenanceMode => "System under maintenance",
            
            ContractError::InvalidSignature => "Invalid signature",
            ContractError::InvalidNonce => "Invalid nonce",
            ContractError::InvalidTimestamp => "Invalid timestamp",
            ContractError::InvalidHash => "Invalid hash",
            ContractError::ValidationFailed => "Validation failed",
            
            ContractError::SlashingConditionMet => "Slashing condition met",
            ContractError::LiquidationTriggered => "Liquidation triggered",
            ContractError::InsufficientCollateral => "Insufficient collateral",
            ContractError::PriceOracleError => "Price oracle error",
            ContractError::MarketConditionError => "Market condition error",
        }
    }
    
    /// Check if error is recoverable
    pub fn is_recoverable(&self) -> bool {
        match self {
            ContractError::Unauthorized => false,
            ContractError::InvalidInput => true,
            ContractError::NotFound => false,
            ContractError::AlreadyExists => false,
            ContractError::InsufficientBalance => true,
            ContractError::InsufficientAllowance => true,
            ContractError::Overflow => false,
            ContractError::Underflow => false,
            ContractError::DivisionByZero => false,
            
            ContractError::ContractPaused => true,
            ContractError::ContractNotPaused => false,
            ContractError::InvalidState => false,
            ContractError::StateTransitionNotAllowed => true,
            
            ContractError::InvalidConfiguration => true,
            ContractError::ConfigurationLocked => false,
            ContractError::InvalidParameter => true,
            
            ContractError::AccessDenied => false,
            ContractError::InvalidAddress => true,
            ContractError::AddressBlacklisted => false,
            ContractError::NotRegistered => true,
            ContractError::AlreadyRegistered => false,
            
            ContractError::CharacterNotFound => false,
            ContractError::InvalidCharacterLevel => true,
            ContractError::CharacterNotOwned => false,
            ContractError::CharacterAlreadyExists => false,
            ContractError::InvalidCharacterClass => true,
            ContractError::CharacterDead => false,
            ContractError::InsufficientCharacterStats => true,
            
            ContractError::QuestNotFound => false,
            ContractError::QuestNotAvailable => true,
            ContractError::QuestAlreadyCompleted => false,
            ContractError::QuestExpired => false,
            ContractError::InsufficientQuestRequirements => true,
            ContractError::InvalidQuestDifficulty => true,
            ContractError::QuestNotInProgress => true,
            
            ContractError::BattleNotFound => false,
            ContractError::BattleNotAvailable => true,
            ContractError::BattleAlreadyCompleted => false,
            ContractError::InvalidBattleOpponent => true,
            ContractError::InsufficientBattleEntry => true,
            ContractError::BattleInProgress => false,
            ContractError::InvalidBattleResult => true,
            ContractError::BattleTimeout => false,
            
            ContractError::TournamentNotFound => false,
            ContractError::TournamentNotActive => true,
            ContractError::TournamentAlreadyStarted => false,
            ContractError::TournamentFull => true,
            ContractError::InsufficientTournamentEntry => true,
            ContractError::TournamentRegistrationClosed => false,
            ContractError::InvalidTournamentFormat => true,
            ContractError::TournamentNotCompleted => false,
            
            ContractError::ItemNotFound => false,
            ContractError::ItemNotOwned => false,
            ContractError::ItemNotTradable => false,
            ContractError::ItemAlreadyEquipped => true,
            ContractError::InvalidItemType => true,
            ContractError::InsufficientItemStats => true,
            ContractError::ItemExpired => false,
            
            ContractError::GuildNotFound => false,
            ContractError::GuildNotActive => true,
            ContractError::GuildAlreadyExists => false,
            ContractError::GuildMemberLimit => true,
            ContractError::NotGuildMember => true,
            ContractError::GuildPermissionDenied => true,
            ContractError::GuildLeaderRequired => false,
            ContractError::GuildAlreadyMember => false,
            
            ContractError::AchievementNotFound => false,
            ContractError::AchievementAlreadyUnlocked => false,
            ContractError::InsufficientAchievementRequirements => true,
            ContractError::InvalidAchievementCategory => true,
            
            ContractError::StakingPositionNotFound => false,
            ContractError::StakingPositionActive => false,
            ContractError::StakingPositionExpired => true,
            ContractError::InsufficientStakingAmount => true,
            ContractError::InvalidStakingDuration => true,
            ContractError::StakingPositionAlreadyExists => false,
            
            ContractError::NFTNotFound => false,
            ContractError::NFTNotOwned => false,
            ContractError::NFTAlreadyMinted => false,
            ContractError::InvalidNFTMetadata => true,
            ContractError::NFTTransferLocked => false,
            ContractError::InsufficientNFTRoyalty => true,
            
            ContractError::TokenNotFound => false,
            ContractError::InvalidTokenAmount => true,
            ContractError::TokenTransferFailed => true,
            ContractError::InsufficientTokenBalance => true,
            ContractError::TokenMintFailed => false,
            ContractError::TokenBurnFailed => false,
            
            ContractError::InternalError => false,
            ContractError::NetworkError => true,
            ContractError::TemporarilyUnavailable => true,
            ContractError::RateLimitExceeded => true,
            ContractError::MaintenanceMode => true,
            
            ContractError::InvalidSignature => false,
            ContractError::InvalidNonce => true,
            ContractError::InvalidTimestamp => true,
            ContractError::InvalidHash => false,
            ContractError::ValidationFailed => true,
            
            ContractError::SlashingConditionMet => false,
            ContractError::LiquidationTriggered => false,
            ContractError::InsufficientCollateral => true,
            ContractError::PriceOracleError => true,
            ContractError::MarketConditionError => true,
        }
    }
    
    /// Get error severity level
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            ContractError::Unauthorized => ErrorSeverity::High,
            ContractError::InvalidInput => ErrorSeverity::Low,
            ContractError::NotFound => ErrorSeverity::Medium,
            ContractError::AlreadyExists => ErrorSeverity::Medium,
            ContractError::InsufficientBalance => ErrorSeverity::Medium,
            ContractError::InsufficientAllowance => ErrorSeverity::Medium,
            ContractError::Overflow => ErrorSeverity::Critical,
            ContractError::Underflow => ErrorSeverity::Critical,
            ContractError::DivisionByZero => ErrorSeverity::Critical,
            
            ContractError::ContractPaused => ErrorSeverity::Medium,
            ContractError::ContractNotPaused => ErrorSeverity::Low,
            ContractError::InvalidState => ErrorSeverity::High,
            ContractError::StateTransitionNotAllowed => ErrorSeverity::Medium,
            
            ContractError::InvalidConfiguration => ErrorSeverity::High,
            ContractError::ConfigurationLocked => ErrorSeverity::Medium,
            ContractError::InvalidParameter => ErrorSeverity::Low,
            
            ContractError::AccessDenied => ErrorSeverity::High,
            ContractError::InvalidAddress => ErrorSeverity::Low,
            ContractError::AddressBlacklisted => ErrorSeverity::High,
            ContractError::NotRegistered => ErrorSeverity::Medium,
            ContractError::AlreadyRegistered => ErrorSeverity::Medium,
            
            ContractError::CharacterNotFound => ErrorSeverity::Medium,
            ContractError::InvalidCharacterLevel => ErrorSeverity::Low,
            ContractError::CharacterNotOwned => ErrorSeverity::High,
            ContractError::CharacterAlreadyExists => ErrorSeverity::Medium,
            ContractError::InvalidCharacterClass => ErrorSeverity::Low,
            ContractError::CharacterDead => ErrorSeverity::High,
            ContractError::InsufficientCharacterStats => ErrorSeverity::Medium,
            
            ContractError::QuestNotFound => ErrorSeverity::Medium,
            ContractError::QuestNotAvailable => ErrorSeverity::Medium,
            ContractError::QuestAlreadyCompleted => ErrorSeverity::Low,
            ContractError::QuestExpired => ErrorSeverity::Medium,
            ContractError::InsufficientQuestRequirements => ErrorSeverity::Medium,
            ContractError::InvalidQuestDifficulty => ErrorSeverity::Low,
            ContractError::QuestNotInProgress => ErrorSeverity::Medium,
            
            ContractError::BattleNotFound => ErrorSeverity::Medium,
            ContractError::BattleNotAvailable => ErrorSeverity::Medium,
            ContractError::BattleAlreadyCompleted => ErrorSeverity::Low,
            ContractError::InvalidBattleOpponent => ErrorSeverity::Medium,
            ContractError::InsufficientBattleEntry => ErrorSeverity::Medium,
            ContractError::BattleInProgress => ErrorSeverity::Low,
            ContractError::InvalidBattleResult => ErrorSeverity::Medium,
            ContractError::BattleTimeout => ErrorSeverity::Medium,
            
            ContractError::TournamentNotFound => ErrorSeverity::Medium,
            ContractError::TournamentNotActive => ErrorSeverity::Medium,
            ContractError::TournamentAlreadyStarted => ErrorSeverity::Low,
            ContractError::TournamentFull => ErrorSeverity::Medium,
            ContractError::InsufficientTournamentEntry => ErrorSeverity::Medium,
            ContractError::TournamentRegistrationClosed => ErrorSeverity::Low,
            ContractError::InvalidTournamentFormat => ErrorSeverity::Low,
            ContractError::TournamentNotCompleted => ErrorSeverity::Medium,
            
            ContractError::ItemNotFound => ErrorSeverity::Medium,
            ContractError::ItemNotOwned => ErrorSeverity::High,
            ContractError::ItemNotTradable => ErrorSeverity::Medium,
            ContractError::ItemAlreadyEquipped => ErrorSeverity::Low,
            ContractError::InvalidItemType => ErrorSeverity::Low,
            ContractError::InsufficientItemStats => ErrorSeverity::Medium,
            ContractError::ItemExpired => ErrorSeverity::Medium,
            
            ContractError::GuildNotFound => ErrorSeverity::Medium,
            ContractError::GuildNotActive => ErrorSeverity::Medium,
            ContractError::GuildAlreadyExists => ErrorSeverity::Medium,
            ContractError::GuildMemberLimit => ErrorSeverity::Medium,
            ContractError::NotGuildMember => ErrorSeverity::Medium,
            ContractError::GuildPermissionDenied => ErrorSeverity::Medium,
            ContractError::GuildLeaderRequired => ErrorSeverity::High,
            ContractError::GuildAlreadyMember => ErrorSeverity::Low,
            
            ContractError::AchievementNotFound => ErrorSeverity::Medium,
            ContractError::AchievementAlreadyUnlocked => ErrorSeverity::Low,
            ContractError::InsufficientAchievementRequirements => ErrorSeverity::Medium,
            ContractError::InvalidAchievementCategory => ErrorSeverity::Low,
            
            ContractError::StakingPositionNotFound => ErrorSeverity::Medium,
            ContractError::StakingPositionActive => ErrorSeverity::Low,
            ContractError::StakingPositionExpired => ErrorSeverity::Medium,
            ContractError::InsufficientStakingAmount => ErrorSeverity::Medium,
            ContractError::InvalidStakingDuration => ErrorSeverity::Low,
            ContractError::StakingPositionAlreadyExists => ErrorSeverity::Low,
            
            ContractError::NFTNotFound => ErrorSeverity::Medium,
            ContractError::NFTNotOwned => ErrorSeverity::High,
            ContractError::NFTAlreadyMinted => ErrorSeverity::Low,
            ContractError::InvalidNFTMetadata => ErrorSeverity::Medium,
            ContractError::NFTTransferLocked => ErrorSeverity::Medium,
            ContractError::InsufficientNFTRoyalty => ErrorSeverity::Medium,
            
            ContractError::TokenNotFound => ErrorSeverity::Medium,
            ContractError::InvalidTokenAmount => ErrorSeverity::Low,
            ContractError::TokenTransferFailed => ErrorSeverity::High,
            ContractError::InsufficientTokenBalance => ErrorSeverity::Medium,
            ContractError::TokenMintFailed => ErrorSeverity::High,
            ContractError::TokenBurnFailed => ErrorSeverity::High,
            
            ContractError::InternalError => ErrorSeverity::Critical,
            ContractError::NetworkError => ErrorSeverity::Medium,
            ContractError::TemporarilyUnavailable => ErrorSeverity::Medium,
            ContractError::RateLimitExceeded => ErrorSeverity::Low,
            ContractError::MaintenanceMode => ErrorSeverity::High,
            
            ContractError::InvalidSignature => ErrorSeverity::High,
            ContractError::InvalidNonce => ErrorSeverity::Medium,
            ContractError::InvalidTimestamp => ErrorSeverity::Medium,
            ContractError::InvalidHash => ErrorSeverity::Medium,
            ContractError::ValidationFailed => ErrorSeverity::Medium,
            
            ContractError::SlashingConditionMet => ErrorSeverity::High,
            ContractError::LiquidationTriggered => ErrorSeverity::High,
            ContractError::InsufficientCollateral => ErrorSeverity::High,
            ContractError::PriceOracleError => ErrorSeverity::Medium,
            ContractError::MarketConditionError => ErrorSeverity::Medium,
        }
    }
}

/// Error severity levels
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorSeverity {
    Low,
    Medium,
    High,
    Critical,
}
