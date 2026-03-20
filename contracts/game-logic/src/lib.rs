//! # BattleQuest Game Logic Contract
//! 
//! This contract manages core game mechanics including characters, quests, battles, and tournaments.

#![no_std]

use soroban_sdk::{
    contractimpl, contracttype, Address, Bytes, Symbol, String, Vec, Map, u64, u128, u32, u8, bool, Env,
    log, contracterror,
};

use battlequest_shared::{
    Character, CharacterClass, CharacterRarity, Quest, QuestStatus, Battle, BattleStatus, BattleResult,
    Tournament, TournamentStatus, Item, ItemType, Guild, PlayerProfile, Achievement, StakingPosition,
    ContractState, GameConfig, ContractError, ContractResult, utils, constants,
};

/// Game Logic Contract
#[contractimpl]
#[contracttype]
pub struct GameLogic {
    state: ContractState,
}

impl GameLogic {
    /// Initialize the game logic contract
    /// 
    /// # Arguments
    /// * `admin` - The contract administrator address
    /// * `config` - Initial game configuration
    pub fn initialize(env: Env, admin: Address, config: GameConfig) {
        // Validate configuration
        config.validate().unwrap();
        
        // Create initial state
        let state = ContractState::new(admin);
        
        // Store state
        env.storage().instance().set(&constants::STATE_KEY, &state);
        
        log!(&env, "GameLogic initialized by admin: {}", admin);
    }

    /// Create a new character
    /// 
    /// # Arguments
    /// * `owner` - Character owner address
    /// * `name` - Character name
    /// * `class` - Character class
    /// * `rarity` - Character rarity
    /// * `metadata_hash` - Character metadata hash
    /// 
    /// # Returns
    /// * `Bytes` - Unique character identifier
    pub fn create_character(
        env: Env,
        owner: Address,
        name: String,
        class: CharacterClass,
        rarity: CharacterRarity,
        metadata_hash: Bytes,
    ) -> Bytes {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Validate inputs
        if name.is_empty() {
            panic!("Character name cannot be empty");
        }
        
        if !utils::validate_address(&owner) {
            panic!("Invalid owner address");
        }
        
        // Generate unique character ID
        let character_id = utils::generate_unique_id(&env, &Symbol::new(&env, "CHAR"));
        
        // Calculate base stats based on class and rarity
        let (base_health, base_attack, base_defense, base_speed) = Self::calculate_base_stats(&class, &rarity);
        
        // Create character
        let character = Character {
            id: character_id.clone(),
            name: name.clone(),
            class,
            level: 1,
            experience: 0,
            health: base_health,
            max_health: base_health,
            attack: base_attack,
            defense: base_defense,
            speed: base_speed,
            rarity,
            owner,
            created_at: env.ledger().timestamp(),
            updated_at: env.ledger().timestamp(),
            equipped_items: Vec::new(&env),
            skills: Vec::new(&env),
            metadata_hash,
        };
        
        // Store character
        let character_key = Symbol::new(&env, "CHARACTER");
        let mut characters: Map<Bytes, Character> = env.storage().persistent().get(&character_key).unwrap_or(Map::new(&env));
        characters.set(character_id.clone(), character);
        env.storage().persistent().set(&character_key, characters);
        
        // Update player profile
        Self::update_player_profile(&env, &owner, 1, 0, 1, 0, 0);
        
        // Emit event
        env.events().publish(
            battlequest_shared::CharacterCreated {
                character_id: character_id.clone(),
                owner,
                name,
                character_class: class as u32,
                rarity: rarity as u32,
                level: 1,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Character created: {} for owner: {}", character_id, owner);
        
        character_id
    }

    /// Level up a character
    /// 
    /// # Arguments
    /// * `character_id` - Character identifier
    /// * `experience_gained` - Experience points to add
    /// * `owner` - Character owner address
    pub fn level_up_character(
        env: Env,
        character_id: Bytes,
        experience_gained: u64,
        owner: Address,
    ) {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Get character
        let mut character = Self::get_character(&env, character_id.clone());
        
        // Validate ownership
        if character.owner != owner {
            panic!("Only character owner can level up");
        }
        
        let old_level = character.level;
        character.experience += experience_gained;
        
        // Calculate new level (1000 XP per level)
        let new_level = (character.experience / 1000) + 1;
        
        if new_level > constants::MAX_CHARACTER_LEVEL {
            character.level = constants::MAX_CHARACTER_LEVEL;
        } else if new_level > old_level {
            character.level = new_level;
            
            // Increase stats on level up
            let stat_increase = new_level - old_level;
            character.max_health += stat_increase * 10;
            character.health = character.max_health;
            character.attack += stat_increase * 5;
            character.defense += stat_increase * 5;
            character.speed += stat_increase * 2;
            
            // Update player profile
            Self::update_player_profile(&env, &owner, character.level, character.experience, 0, 0, 0);
            
            // Emit level up event
            env.events().publish(
                battlequest_shared::CharacterLeveledUp {
                    character_id: character_id.clone(),
                    owner,
                    old_level,
                    new_level,
                    timestamp: env.ledger().timestamp(),
                },
            );
            
            log!(&env, "Character {} leveled up from {} to {}", character_id, old_level, new_level);
        }
        
        character.updated_at = env.ledger().timestamp();
        
        // Store updated character
        let character_key = Symbol::new(&env, "CHARACTER");
        let mut characters: Map<Bytes, Character> = env.storage().persistent().get(&character_key).unwrap();
        characters.set(character_id, character);
        env.storage().persistent().set(&character_key, characters);
    }

    /// Create a new quest
    /// 
    /// # Arguments
    /// * `creator` - Quest creator address
    /// * `title` - Quest title
    /// * `description` - Quest description
    /// * `difficulty` - Quest difficulty (1-5)
    /// * `experience_reward` - Experience reward
    /// * `token_reward` - Token reward
    /// * `duration_hours` - Quest duration in hours
    /// 
    /// # Returns
    /// * `Bytes` - Unique quest identifier
    pub fn create_quest(
        env: Env,
        creator: Address,
        title: String,
        description: String,
        difficulty: u8,
        experience_reward: u64,
        token_reward: u128,
        duration_hours: u32,
    ) -> Bytes {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Validate inputs
        if title.is_empty() || description.is_empty() {
            panic!("Quest title and description cannot be empty");
        }
        
        if difficulty < constants::MIN_QUEST_DIFFICULTY || difficulty > constants::MAX_QUEST_DIFFICULTY {
            panic!("Invalid quest difficulty");
        }
        
        if experience_reward == 0 || token_reward == 0 {
            panic!("Quest rewards must be greater than 0");
        }
        
        // Generate unique quest ID
        let quest_id = utils::generate_unique_id(&env, &Symbol::new(&env, "QUEST"));
        
        // Calculate expiration time
        let expires_at = env.ledger().timestamp() + (u64::from(duration_hours) * 3600);
        
        // Create quest
        let quest = Quest {
            id: quest_id.clone(),
            title: title.clone(),
            description: description.clone(),
            difficulty,
            required_level: difficulty * 10, // Level requirement = difficulty * 10
            experience_reward,
            token_reward,
            item_rewards: Vec::new(&env),
            status: QuestStatus::Available,
            creator,
            created_at: env.ledger().timestamp(),
            expires_at,
            requirements: Vec::new(&env),
        };
        
        // Store quest
        let quest_key = Symbol::new(&env, "QUEST");
        let mut quests: Map<Bytes, Quest> = env.storage().persistent().get(&quest_key).unwrap_or(Map::new(&env));
        quests.set(quest_id.clone(), quest);
        env.storage().persistent().set(&quest_key, quests);
        
        // Emit event
        env.events().publish(
            battlequest_shared::QuestCreated {
                quest_id: quest_id.clone(),
                creator,
                title,
                difficulty,
                experience_reward,
                token_reward,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Quest created: {} by creator: {}", quest_id, creator);
        
        quest_id
    }

    /// Accept a quest
    /// 
    /// # Arguments
    /// * `quest_id` - Quest identifier
    /// * `player` - Player address
    /// * `character_id` - Character identifier
    pub fn accept_quest(
        env: Env,
        quest_id: Bytes,
        player: Address,
        character_id: Bytes,
    ) {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Get quest and character
        let mut quest = Self::get_quest(&env, quest_id.clone());
        let character = Self::get_character(&env, character_id.clone());
        
        // Validate quest availability
        if quest.status != QuestStatus::Available {
            panic!("Quest is not available");
        }
        
        if quest.expires_at < env.ledger().timestamp() {
            panic!("Quest has expired");
        }
        
        if character.level < quest.required_level {
            panic!("Character level too low for this quest");
        }
        
        if character.owner != player {
            panic!("Character not owned by player");
        }
        
        // Update quest status
        quest.status = QuestStatus::InProgress;
        
        // Store updated quest
        let quest_key = Symbol::new(&env, "QUEST");
        let mut quests: Map<Bytes, Quest> = env.storage().persistent().get(&quest_key).unwrap();
        quests.set(quest_id.clone(), quest);
        env.storage().persistent().set(&quest_key, quests);
        
        // Emit event
        env.events().publish(
            battlequest_shared::QuestAccepted {
                quest_id: quest_id.clone(),
                player,
                character_id,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Quest {} accepted by player: {}", quest_id, player);
    }

    /// Complete a quest
    /// 
    /// # Arguments
    /// * `quest_id` - Quest identifier
    /// * `player` - Player address
    /// * `character_id` - Character identifier
    pub fn complete_quest(
        env: Env,
        quest_id: Bytes,
        player: Address,
        character_id: Bytes,
    ) {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Get quest and character
        let mut quest = Self::get_quest(&env, quest_id.clone());
        let character = Self::get_character(&env, character_id.clone());
        
        // Validate quest completion
        if quest.status != QuestStatus::InProgress {
            panic!("Quest is not in progress");
        }
        
        if character.owner != player {
            panic!("Character not owned by player");
        }
        
        // Update quest status
        quest.status = QuestStatus::Completed;
        
        // Calculate rewards with multiplier
        let state: ContractState = env.storage().instance().get(&constants::STATE_KEY).unwrap();
        let final_token_reward = utils::calculate_quest_reward(
            quest.token_reward,
            quest.difficulty,
            character.level,
            state.config.quest_reward_multiplier,
        );
        
        // Update character experience
        Self::level_up_character(&env, character_id.clone(), quest.experience_reward, player);
        
        // Store updated quest
        let quest_key = Symbol::new(&env, "QUEST");
        let mut quests: Map<Bytes, Quest> = env.storage().persistent().get(&quest_key).unwrap();
        quests.set(quest_id.clone(), quest);
        env.storage().persistent().set(&quest_key, quests);
        
        // Emit event
        env.events().publish(
            battlequest_shared::QuestCompleted {
                quest_id: quest_id.clone(),
                player,
                character_id,
                experience_gained: quest.experience_reward,
                tokens_earned: final_token_reward,
                items_earned: quest.item_rewards.clone(),
                completion_time: env.ledger().timestamp(),
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Quest {} completed by player: {}", quest_id, player);
    }

    /// Create a new battle
    /// 
    /// # Arguments
    /// * `creator` - Battle creator address
    /// * `opponent` - Opponent address
    /// * `creator_character` - Creator's character ID
    /// * `opponent_character` - Opponent's character ID
    /// * `entry_fee` - Entry fee for both players
    /// 
    /// # Returns
    /// * `Bytes` - Unique battle identifier
    pub fn create_battle(
        env: Env,
        creator: Address,
        opponent: Address,
        creator_character: Bytes,
        opponent_character: Bytes,
        entry_fee: u128,
    ) -> Bytes {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Validate characters
        let creator_char = Self::get_character(&env, creator_character.clone());
        let opponent_char = Self::get_character(&env, opponent_character.clone());
        
        if creator_char.owner != creator {
            panic!("Creator character not owned by creator");
        }
        
        if opponent_char.owner != opponent {
            panic!("Opponent character not owned by opponent");
        }
        
        // Generate unique battle ID
        let battle_id = utils::generate_unique_id(&env, &Symbol::new(&env, "BATTLE"));
        
        // Calculate prize pool (entry_fee * 2)
        let prize_pool = entry_fee * 2;
        
        // Create battle
        let battle = Battle {
            id: battle_id.clone(),
            creator,
            opponent,
            status: BattleStatus::Waiting,
            entry_fee,
            prize_pool,
            creator_character: creator_character.clone(),
            opponent_character: opponent_character.clone(),
            created_at: env.ledger().timestamp(),
            completed_at: None,
            result: None,
            battle_logs: Vec::new(&env),
        };
        
        // Store battle
        let battle_key = Symbol::new(&env, "BATTLE");
        let mut battles: Map<Bytes, Battle> = env.storage().persistent().get(&battle_key).unwrap_or(Map::new(&env));
        battles.set(battle_id.clone(), battle);
        env.storage().persistent().set(&battle_key, battles);
        
        // Emit event
        env.events().publish(
            battlequest_shared::BattleCreated {
                battle_id: battle_id.clone(),
                creator,
                opponent,
                entry_fee,
                prize_pool,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Battle created: {} between {} and {}", battle_id, creator, opponent);
        
        battle_id
    }

    /// Start a battle (both players must agree)
    /// 
    /// # Arguments
    /// * `battle_id` - Battle identifier
    /// * `player` - Player address accepting the battle
    pub fn start_battle(
        env: Env,
        battle_id: Bytes,
        player: Address,
    ) {
        // Check if contract is paused
        if utils::is_paused(&env) {
            panic!("Contract is paused");
        }
        
        // Get battle
        let mut battle = Self::get_battle(&env, battle_id.clone());
        
        // Validate battle start
        if battle.status != BattleStatus::Waiting {
            panic!("Battle is not waiting to start");
        }
        
        if battle.creator != player && battle.opponent != player {
            panic!("Only battle participants can start the battle");
        }
        
        // Update battle status
        battle.status = BattleStatus::InProgress;
        
        // Store updated battle
        let battle_key = Symbol::new(&env, "BATTLE");
        let mut battles: Map<Bytes, Battle> = env.storage().persistent().get(&battle_key).unwrap();
        battles.set(battle_id.clone(), battle);
        env.storage().persistent().set(&battle_key, battles);
        
        // Emit event
        env.events().publish(
            battlequest_shared::BattleStarted {
                battle_id: battle_id.clone(),
                creator: battle.creator,
                opponent: battle.opponent,
                creator_character: battle.creator_character.clone(),
                opponent_character: battle.opponent_character.clone(),
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Battle {} started", battle_id);
    }

    /// Helper function to calculate base stats
    fn calculate_base_stats(class: &CharacterClass, rarity: &CharacterRarity) -> (u32, u32, u32, u32) {
        let class_multiplier = class.get_bonus_multiplier();
        let rarity_multiplier = u32::from(rarity.to_score());
        
        let base_stat = 100 * rarity_multiplier;
        let health = base_stat;
        let attack = (base_stat * class_multiplier) / 100;
        let defense = (base_stat * 90) / 100; // 90% of attack
        let speed = (base_stat * 80) / 100; // 80% of attack
        
        (health, attack, defense, speed)
    }

    /// Helper function to update player profile
    fn update_player_profile(env: &Env, player: &Address, level: u32, experience: u64, battles_won: u32, battles_lost: u32, quests_completed: u32) {
        let profile_key = Symbol::new(env, "PROFILE");
        let mut profile: PlayerProfile = env.storage().persistent().get(&profile_key).unwrap_or(PlayerProfile {
            address: player.clone(),
            username: String::from_str(&"Player"),
            level: 1,
            total_experience: 0,
            battles_won: 0,
            battles_lost: 0,
            quests_completed: 0,
            current_guild: None,
            reputation: 0,
            registered_at: env.ledger().timestamp(),
            last_active: env.ledger().timestamp(),
            achievements: Vec::new(env),
            settings: battlequest_shared::PlayerSettings {
                public_profile: true,
                allow_battle_requests: true,
                allow_guild_invitations: true,
                notifications: true,
                language: String::from_str(&"en"),
            },
        });
        
        // Update profile stats
        if level > profile.level {
            profile.level = level;
        }
        if experience > profile.total_experience {
            profile.total_experience = experience;
        }
        if battles_won > profile.battles_won {
            profile.battles_won = battles_won;
        }
        if battles_lost > profile.battles_lost {
            profile.battles_lost = battles_lost;
        }
        if quests_completed > profile.quests_completed {
            profile.quests_completed = quests_completed;
        }
        
        profile.last_active = env.ledger().timestamp();
        
        // Store updated profile
        env.storage().persistent().set(&profile_key, profile);
    }

    /// Get character information
    /// 
    /// # Arguments
    /// * `character_id` - Character identifier
    /// 
    /// # Returns
    /// * `Character` - Character information
    pub fn get_character(env: Env, character_id: Bytes) -> Character {
        let character_key = Symbol::new(&env, "CHARACTER");
        let characters: Map<Bytes, Character> = env.storage().persistent().get(&character_key).unwrap();
        
        characters.get(character_id.clone()).unwrap_or_else(|| {
            panic!("Character not found: {}", character_id);
        })
    }

    /// Get quest information
    /// 
    /// # Arguments
    /// * `quest_id` - Quest identifier
    /// 
    /// # Returns
    /// * `Quest` - Quest information
    pub fn get_quest(env: Env, quest_id: Bytes) -> Quest {
        let quest_key = Symbol::new(&env, "QUEST");
        let quests: Map<Bytes, Quest> = env.storage().persistent().get(&quest_key).unwrap();
        
        quests.get(quest_id.clone()).unwrap_or_else(|| {
            panic!("Quest not found: {}", quest_id);
        })
    }

    /// Get battle information
    /// 
    /// # Arguments
    /// * `battle_id` - Battle identifier
    /// 
    /// # Returns
    /// * `Battle` - Battle information
    pub fn get_battle(env: Env, battle_id: Bytes) -> Battle {
        let battle_key = Symbol::new(&env, "BATTLE");
        let battles: Map<Bytes, Battle> = env.storage().persistent().get(&battle_key).unwrap();
        
        battles.get(battle_id.clone()).unwrap_or_else(|| {
            panic!("Battle not found: {}", battle_id);
        })
    }

    /// Get player profile
    /// 
    /// # Arguments
    /// * `player` - Player address
    /// 
    /// # Returns
    /// * `PlayerProfile` - Player profile information
    pub fn get_player_profile(env: Env, player: Address) -> PlayerProfile {
        let profile_key = Symbol::new(&env, "PROFILE");
        env.storage().persistent().get(&profile_key).unwrap_or_else(|| {
            panic!("Player profile not found: {}", player);
        })
    }

    /// Get contract configuration
    /// 
    /// # Returns
    /// * `GameConfig` - Current game configuration
    pub fn get_config(env: Env) -> GameConfig {
        let state: ContractState = env.storage().instance().get(&constants::STATE_KEY).unwrap();
        state.config
    }

    /// Update contract configuration (admin only)
    /// 
    /// # Arguments
    /// * `new_config` - New configuration
    /// * `admin` - Admin address
    pub fn update_config(env: Env, new_config: GameConfig, admin: Address) {
        let state: ContractState = env.storage().instance().get(&constants::STATE_KEY).unwrap();
        
        if state.admin != admin {
            panic!("Only admin can update configuration");
        }
        
        // Validate new configuration
        new_config.validate().unwrap();
        
        // Update state
        let mut updated_state = state;
        updated_state.config = new_config;
        env.storage().instance().set(&constants::STATE_KEY, updated_state);
        
        log!(&env, "Configuration updated by admin: {}", admin);
    }

    /// Pause contract (admin only)
    /// 
    /// # Arguments
    /// * `admin` - Admin address
    /// * `reason` - Pause reason
    pub fn pause_contract(env: Env, admin: Address, reason: String) {
        let mut state: ContractState = env.storage().instance().get(&constants::STATE_KEY).unwrap();
        
        if state.admin != admin {
            panic!("Only admin can pause contract");
        }
        
        state.paused = true;
        env.storage().instance().set(&constants::STATE_KEY, state);
        
        // Emit event
        env.events().publish(
            battlequest_shared::ContractPaused {
                paused_by: admin,
                reason,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Contract paused by admin: {} for reason: {}", admin, reason);
    }

    /// Unpause contract (admin only)
    /// 
    /// # Arguments
    /// * `admin` - Admin address
    /// * `reason` - Unpause reason
    pub fn unpause_contract(env: Env, admin: Address, reason: String) {
        let mut state: ContractState = env.storage().instance().get(&constants::STATE_KEY).unwrap();
        
        if state.admin != admin {
            panic!("Only admin can unpause contract");
        }
        
        state.paused = false;
        env.storage().instance().set(&constants::STATE_KEY, state);
        
        // Emit event
        env.events().publish(
            battlequest_shared::ContractUnpaused {
                unpaused_by: admin,
                reason,
                timestamp: env.ledger().timestamp(),
            },
        );
        
        log!(&env, "Contract unpaused by admin: {} for reason: {}", admin, reason);
    }
}
