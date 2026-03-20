using UnityEngine;
using StellarSdk;
using System.Threading.Tasks;
using System.Collections.Generic;

/// Stellar Wallet Integration for BattleQuest
/// Handles wallet connections, transactions, and blockchain interactions
public class StellarWallet : MonoBehaviour
{
    [Header("Stellar Wallet Integration")]
    
    [SerializeField] public string walletType = "Freighter"; // or "Albedo", "Rabet"
    [SerializeField] public bool autoConnect = true;
    
    // Wallet state
    public bool IsConnected { get; private set; }
    public string PublicKey { get; private set; }
    public string WalletAddress { get; private set; }
    public decimal Balance { get; private set; }
    
    // Events
    public System.Action<string> OnWalletConnected;
    public System.Action<string> OnWalletDisconnected;
    public System.Action<decimal> OnBalanceChanged;
    public System.Action<string> OnTransactionCompleted;
    public System.Action<string> OnTransactionFailed;
    
    // Stellar SDK wrapper
    private StellarSdkWrapper stellarSdk;
    
    private void Start()
    {
        Debug.Log("🔗 Stellar Wallet Manager Starting...");
        
        if (autoConnect)
        {
            _ = ConnectWallet();
        }
    }
    
    /// Connect to Stellar wallet
    public async Task<bool> ConnectWallet()
    {
        try
        {
            Debug.Log($"🔗 Connecting to {walletType} wallet...");
            
            // Initialize Stellar SDK
            stellarSdk = new StellarSdkWrapper();
            
            // Connect based on wallet type
            bool connected = false;
            switch (walletType.ToLower())
            {
                case "freighter":
                    connected = await stellarSdk.ConnectFreighter();
                    break;
                case "albedo":
                    connected = await stellarSdk.ConnectAlbedo();
                    break;
                case "rabet":
                    connected = await stellarSdk.ConnectRabet();
                    break;
                default:
                    Debug.LogError($"❌ Unsupported wallet type: {walletType}");
                    return false;
            }
            
            if (connected)
            {
                // Get wallet info
                PublicKey = await stellarSdk.GetPublicKey();
                WalletAddress = await stellarSdk.GetAddress();
                Balance = await stellarSdk.GetBalance();
                
                IsConnected = true;
                
                Debug.Log($"✅ Wallet connected: {WalletAddress}");
                Debug.Log($"🔑 Public Key: {PublicKey}");
                Debug.Log($"💰 Balance: {Balance} XLM");
                
                OnWalletConnected?.Invoke(WalletAddress);
                OnBalanceChanged?.Invoke(Balance);
                
                return true;
            }
            else
            {
                Debug.LogError("❌ Failed to connect to wallet");
                return false;
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Wallet connection error: {e.Message}");
            return false;
        }
    }
    
    /// Disconnect from wallet
    public void Disconnect()
    {
        try
        {
            if (stellarSdk != null)
            {
                stellarSdk.Disconnect();
                IsConnected = false;
                PublicKey = string.Empty;
                WalletAddress = string.Empty;
                Balance = 0;
                
                Debug.Log("🔌 Wallet disconnected");
                OnWalletDisconnected?.Invoke("Wallet disconnected");
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Wallet disconnection error: {e.Message}");
        }
    }
    
    /// Get wallet balance
    public async Task<decimal> GetBalance()
    {
        if (!IsConnected)
        {
            Debug.LogWarning("⚠️ Wallet not connected");
            return 0;
        }
        
        try
        {
            var balance = await stellarSdk.GetBalance();
            Balance = balance;
            OnBalanceChanged?.Invoke(balance);
            return balance;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to get balance: {e.Message}");
            return Balance;
        }
    }
    
    /// Send transaction
    public async Task<bool> SendTransaction(string destination, decimal amount, string memo = "")
    {
        if (!IsConnected)
        {
            Debug.LogError("❌ Wallet not connected");
            return false;
        }
        
        try
        {
            Debug.Log($"💸 Sending {amount} XLM to {destination}");
            
            var transactionId = await stellarSdk.SendTransaction(destination, amount, memo);
            
            if (!string.IsNullOrEmpty(transactionId))
            {
                Debug.LogError("❌ Transaction failed");
                OnTransactionFailed?.Invoke("Transaction failed");
                return false;
            }
            
            Debug.Log($"✅ Transaction sent: {transactionId}");
            OnTransactionCompleted?.Invoke(transactionId);
            
            // Update balance
            await GetBalance();
            
            return true;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Transaction error: {e.Message}");
            OnTransactionFailed?.Invoke(e.Message);
            return false;
        }
    }
    
    /// Sign and submit transaction
    public async Task<string> SignTransaction(TransactionData transaction)
    {
        if (!IsConnected)
        {
            Debug.LogError("❌ Wallet not connected");
            return string.Empty;
        }
        
        try
        {
            Debug.Log("📝 Signing transaction...");
            
            var signature = await stellarSdk.SignTransaction(transaction);
            
            Debug.Log($"✅ Transaction signed: {signature}");
            return signature;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Transaction signing error: {e.Message}");
            return string.Empty;
        }
    }
    
    /// Get transaction history
    public async Task<List<TransactionRecord>> GetTransactionHistory(int limit = 50)
    {
        if (!IsConnected)
        {
            Debug.LogWarning("⚠️ Wallet not connected");
            return new List<TransactionRecord>();
        }
        
        try
        {
            var history = await stellarSdk.GetTransactionHistory(limit);
            Debug.Log($"📜 Retrieved {history.Count} transactions");
            return history;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to get transaction history: {e.Message}");
            return new List<TransactionRecord>();
        }
    }
    
    /// Initialize wallet for game use
    public async Task<bool> Initialize()
    {
        Debug.Log("🚀 Initializing Stellar wallet for game...");
        
        // Check if already connected
        if (IsConnected)
        {
            Debug.Log("✅ Wallet already connected");
            return true;
        }
        
        // Try to connect
        return await ConnectWallet();
    }
    
    /// Get network information
    public async Task<NetworkInfo> GetNetworkInfo()
    {
        if (!IsConnected)
        {
            return new NetworkInfo();
        }
        
        try
        {
            var networkInfo = await stellarSdk.GetNetworkInfo();
            Debug.Log($"🌐 Network: {networkInfo.Network}, Passphrase: {networkInfo.Passphrase}");
            return networkInfo;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"❌ Failed to get network info: {e.Message}");
            return new NetworkInfo();
        }
    }
    
    /// Switch wallet type
    public void SwitchWalletType(string newWalletType)
    {
        if (walletType.ToLower() != newWalletType.ToLower())
        {
            Debug.Log($"🔄 Switching wallet from {walletType} to {newWalletType}");
            
            // Disconnect current wallet
            Disconnect();
            
            // Update wallet type
            walletType = newWalletType;
            
            // Auto-connect to new wallet
            if (autoConnect)
            {
                _ = ConnectWallet();
            }
        }
    }
    
    private void Update()
    {
        // Monitor balance changes
        if (IsConnected && Time.time % 10f < 0.01f) // Check every 10 seconds
        {
            _ = GetBalance();
        }
    }
    
    private void OnApplicationQuit()
    {
        Debug.Log("🔌 Stellar Wallet Manager Shutting Down...");
        Disconnect();
    }
}

/// Transaction data structure
[System.Serializable]
public class TransactionData
{
    public string Destination;
    public decimal Amount;
    public string Memo;
    public Dictionary<string, object> ContractData;
}

/// Transaction record structure
[System.Serializable]
public class TransactionRecord
{
    public string TransactionId;
    public string Destination;
    public decimal Amount;
    public string Memo;
    public System.DateTime Timestamp;
    public bool IsSuccess;
    public string Hash;
}

/// Network information structure
[System.Serializable]
public class NetworkInfo
{
    public string Network;
    public string Passphrase;
    public string HorizonUrl;
    public bool IsTestnet;
}
