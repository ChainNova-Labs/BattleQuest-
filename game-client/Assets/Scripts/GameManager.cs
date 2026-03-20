using UnityEngine;
using StellarSdk;
using System.Collections;
using System.Threading.Tasks;

/// Main Game Manager for BattleQuest
/// Handles game state, blockchain integration, and core gameplay loop
public class GameManager : MonoBehaviour
{
    [Header("BattleQuest Game Manager")]
    
    [SerializeField] public string stellarNetwork = "testnet";
    [SerializeField] public string contractAddress = "";
    [SerializeField] public GameObject loadingScreen;
    [SerializeField] public GameObject mainMenu;
    [SerializeField] public GameObject battleScene;
    [SerializeField] public GameObject questBoard;
    
    // Singleton instance
    public static GameManager Instance { get; private set; }
    
    // Game state
    public GameState CurrentState { get; private set; }
    public PlayerCharacter CurrentCharacter { get; private set; }
    public Quest ActiveQuest { get; private set; }
    public Battle ActiveBattle { get; private set; }
    
    // Stellar integration
    private StellarWallet stellarWallet;
    private BattleQuestContract gameContract;
    
    // UI references
    [SerializeField] public UICharacterDisplay characterDisplay;
    [SerializeField] public UIQuestPanel questPanel;
    [SerializeField] public UIBattlePanel battlePanel;
    [SerializeField] public UIInventory inventory;
    
    private void Awake()
    {
        // Singleton pattern
        if (Instance == null)
        {
            Instance = this;
            DontDestroyOnLoad(gameObject);
        }
        else
        {
            Destroy(gameObject);
        }
    }
    
    private async void Start()
    {
        Debug.Log("🎮 BattleQuest Game Manager Starting...");
        
        // Initialize game state
        CurrentState = GameState.Loading;
        
        // Show loading screen
        if (loadingScreen != null)
        {
            loadingScreen.SetActive(true);
        }
        
        // Initialize Stellar integration
        await InitializeStellarConnection();
        
        // Load player data
        await LoadPlayerData();
        
        // Transition to main menu
        await Task.Delay(2000); // Simulate loading
        TransitionToState(GameState.MainMenu);
    }
    
    /// Initialize connection to Stellar blockchain
    private async Task InitializeStellarConnection()
    {
        try
        {
            Debug.Log("🔗 Connecting to Stellar network...");
            
            // Initialize Stellar wallet
            stellarWallet = new StellarWallet();
            await stellarWallet.Initialize();
            
            // Initialize contract connection
            gameContract = new BattleQuestContract(contractAddress, stellarNetwork);
            await gameContract.Initialize();
            
            Debug.Log($"✅ Connected to Stellar: {stellarNetwork}");
            Debug.Log($"📋 Contract: {contractAddress}");
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to connect to Stellar: {e.Message}");
            // Show error to user
            ShowConnectionError(e.Message);
        }
    }
    
    /// Load player data from blockchain
    private async Task LoadPlayerData()
    {
        try
        {
            Debug.Log("📥 Loading player data...");
            
            // Get player profile from contract
            var playerAddress = stellarWallet.GetPublicKey();
            var playerProfile = await gameContract.GetPlayerProfile(playerAddress);
            
            if (playerProfile != null)
            {
                Debug.Log($"✅ Player data loaded: Level {playerProfile.Level}");
                
                // Load player's character
                var characters = await gameContract.GetPlayerCharacters(playerAddress);
                if (characters.Count > 0)
                {
                    CurrentCharacter = characters[0]; // Use first character
                    UpdateCharacterDisplay();
                }
            }
            else
            {
                Debug.LogWarning("⚠️ No player data found, creating new character...");
                await CreateNewCharacter();
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to load player data: {e.Message}");
        }
    }
    
    /// Create a new character for the player
    private async Task CreateNewCharacter()
    {
        try
        {
            Debug.Log("🦸 Creating new character...");
            
            // Default character creation
            var characterName = $"Hero_{Random.Range(1000, 9999)}";
            var characterClass = CharacterClass.Warrior; // Default class
            var rarity = CharacterRarity.Common; // Default rarity
            
            // Create character on blockchain
            var characterId = await gameContract.CreateCharacter(
                stellarWallet.GetPublicKey(),
                characterName,
                characterClass,
                rarity,
                System.Text.Encoding.UTF8.GetBytes("default_metadata")
            );
            
            Debug.Log($"✅ Character created: {characterId}");
            
            // Load the new character
            await LoadPlayerData();
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to create character: {e.Message}");
            ShowCharacterCreationError(e.Message);
        }
    }
    
    /// Transition to different game state
    public void TransitionToState(GameState newState)
    {
        Debug.Log($"🔄 Transitioning from {CurrentState} to {newState}");
        
        CurrentState = newState;
        
        // Hide all scenes
        if (mainMenu != null) mainMenu.SetActive(false);
        if (battleScene != null) battleScene.SetActive(false);
        if (questBoard != null) questBoard.SetActive(false);
        if (loadingScreen != null) loadingScreen.SetActive(false);
        
        // Show appropriate scene
        switch (newState)
        {
            case GameState.MainMenu:
                if (mainMenu != null) mainMenu.SetActive(true);
                break;
                
            case GameState.Battle:
                if (battleScene != null) battleScene.SetActive(true);
                break;
                
            case GameState.Quest:
                if (questBoard != null) questBoard.SetActive(true);
                break;
                
            case GameState.Loading:
                if (loadingScreen != null) loadingScreen.SetActive(true);
                break;
        }
    }
    
    /// Start a new quest
    public async void StartQuest(Quest quest)
    {
        try
        {
            Debug.Log($"📜 Starting quest: {quest.Title}");
            
            // Accept quest on blockchain
            await gameContract.AcceptQuest(
                quest.Id,
                stellarWallet.GetPublicKey(),
                CurrentCharacter.Id
            );
            
            // Set active quest
            ActiveQuest = quest;
            
            // Transition to quest scene
            TransitionToState(GameState.Quest);
            
            // Update UI
            if (questPanel != null)
            {
                questPanel.SetQuest(quest);
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to start quest: {e.Message}");
            ShowQuestError(e.Message);
        }
    }
    
    /// Complete current quest
    public async void CompleteQuest()
    {
        if (ActiveQuest == null)
        {
            Debug.LogWarning("⚠️ No active quest to complete");
            return;
        }
        
        try
        {
            Debug.Log($"✅ Completing quest: {ActiveQuest.Title}");
            
            // Complete quest on blockchain
            await gameContract.CompleteQuest(
                ActiveQuest.Id,
                stellarWallet.GetPublicKey(),
                CurrentCharacter.Id
            );
            
            // Clear active quest
            ActiveQuest = null;
            
            // Return to main menu
            TransitionToState(GameState.MainMenu);
            
            // Show completion message
            ShowQuestCompleted(ActiveQuest);
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to complete quest: {e.Message}");
            ShowQuestError(e.Message);
        }
    }
    
    /// Start a new battle
    public async void StartBattle(string opponentAddress, string opponentCharacterId)
    {
        try
        {
            Debug.Log($"⚔️ Starting battle with: {opponentAddress}");
            
            // Create battle on blockchain
            var battleId = await gameContract.CreateBattle(
                stellarWallet.GetPublicKey(),
                opponentAddress,
                CurrentCharacter.Id,
                opponentCharacterId,
                1000000 // 0.0001 XLM entry fee
            );
            
            // Set active battle
            ActiveBattle = new Battle
            {
                Id = battleId,
                Opponent = opponentAddress,
                Status = BattleStatus.Waiting
            };
            
            // Transition to battle scene
            TransitionToState(GameState.Battle);
            
            // Update UI
            if (battlePanel != null)
            {
                battlePanel.SetBattle(ActiveBattle);
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to start battle: {e.Message}");
            ShowBattleError(e.Message);
        }
    }
    
    /// Update character display
    private void UpdateCharacterDisplay()
    {
        if (characterDisplay != null && CurrentCharacter != null)
        {
            characterDisplay.UpdateCharacter(CurrentCharacter);
        }
    }
    
    /// Show connection error
    private void ShowConnectionError(string errorMessage)
    {
        // TODO: Implement UI error display
        Debug.LogError($"Connection Error: {errorMessage}");
    }
    
    /// Show character creation error
    private void ShowCharacterCreationError(string errorMessage)
    {
        // TODO: Implement UI error display
        Debug.LogError($"Character Creation Error: {errorMessage}");
    }
    
    /// Show quest error
    private void ShowQuestError(string errorMessage)
    {
        // TODO: Implement UI error display
        Debug.LogError($"Quest Error: {errorMessage}");
    }
    
    /// Show quest completed
    private void ShowQuestCompleted(Quest quest)
    {
        // TODO: Implement UI success display
        Debug.Log($"Quest Completed: {quest.Title}");
    }
    
    /// Show battle error
    private void ShowBattleError(string errorMessage)
    {
        // TODO: Implement UI error display
        Debug.LogError($"Battle Error: {errorMessage}");
    }
    
    private void Update()
    {
        // Handle real-time updates
        HandleRealTimeUpdates();
    }
    
    /// Handle real-time updates from blockchain
    private async void HandleRealTimeUpdates()
    {
        // Poll for updates every 5 seconds
        if (Time.time % 5f < 0.01f) return;
        
        try
        {
            // Check for battle updates
            if (ActiveBattle != null && ActiveBattle.Status == BattleStatus.InProgress)
            {
                var battleUpdate = await gameContract.GetBattleUpdate(ActiveBattle.Id);
                if (battleUpdate != null)
                {
                    UpdateBattleState(battleUpdate);
                }
            }
            
            // Check for quest updates
            if (ActiveQuest != null && ActiveQuest.Status == QuestStatus.InProgress)
            {
                var questUpdate = await gameContract.GetQuestUpdate(ActiveQuest.Id);
                if (questUpdate != null)
                {
                    UpdateQuestProgress(questUpdate);
                }
            }
        }
        catch (System.Exception e)
        {
            Debug.LogWarning($"⚠️ Real-time update failed: {e.Message}");
        }
    }
    
    /// Update battle state from blockchain
    private void UpdateBattleState(Battle battleUpdate)
    {
        ActiveBattle = battleUpdate;
        
        if (battlePanel != null)
        {
            battlePanel.UpdateBattle(battleUpdate);
        }
        
        // Check for battle completion
        if (battleUpdate.Status == BattleStatus.Completed)
        {
            HandleBattleCompletion(battleUpdate);
        }
    }
    
    /// Handle battle completion
    private async void HandleBattleCompletion(Battle completedBattle)
    {
        Debug.Log($"⚔️ Battle completed: {completedBattle.Winner}");
        
        // Update character experience
        if (completedBattle.Winner == stellarWallet.GetPublicKey())
        {
            await gameContract.LevelUpCharacter(
                CurrentCharacter.Id,
                completedBattle.ExperienceGained,
                stellarWallet.GetPublicKey()
            );
            
            // Reload character data
            await LoadPlayerData();
        }
        
        // Clear active battle
        ActiveBattle = null;
        
        // Show battle results
        ShowBattleResults(completedBattle);
        
        // Return to main menu after delay
        await Task.Delay(3000);
        TransitionToState(GameState.MainMenu);
    }
    
    /// Update quest progress
    private void UpdateQuestProgress(Quest questUpdate)
    {
        ActiveQuest = questUpdate;
        
        if (questPanel != null)
        {
            questPanel.UpdateProgress(questUpdate);
        }
    }
    
    /// Show battle results
    private void ShowBattleResults(Battle battle)
    {
        // TODO: Implement battle results UI
        Debug.Log($"Battle Results: Winner - {battle.Winner}, Duration - {battle.Duration}");
    }
    
    private void OnApplicationQuit()
    {
        Debug.Log("🎮 BattleQuest Game Manager Shutting Down...");
        
        // Cleanup resources
        if (stellarWallet != null)
        {
            stellarWallet.Disconnect();
        }
    }
}

/// Game state enumeration
public enum GameState
{
    Loading,
    MainMenu,
    Battle,
    Quest,
    Inventory,
    Guild,
    Tournament
}

/// Battle status for local tracking
public enum BattleStatus
{
    Waiting,
    InProgress,
    Completed,
    Draw
}
