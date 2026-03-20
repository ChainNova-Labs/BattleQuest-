# 🎮 BattleQuest: Play-to-Earn Adventure Game

[![Build Status](https://github.com/ChainNova-Labs/BattleQuest/workflows/CI/badge.svg)
[![Coverage](https://img.shields.io/badge/coverage-85%25-green)
[![License](https://img.shields.io/badge/license-MIT-blue)
[![Stellar](https://img.shields.io/badge/blockchain-Stellar-purple)]

A blockchain-based play-to-earn (P2E) adventure game where players complete missions, fight battles, earn tokens and NFTs, and trade assets - all secured on the Stellar blockchain.

## 🎯 Game Overview

BattleQuest is a comprehensive Web3 gaming ecosystem that combines traditional RPG mechanics with blockchain technology to deliver true asset ownership and transparent reward systems.

### 🌟 Core Features
- **Epic Missions**: Story-driven quests with varying difficulty levels
- **Strategic Battles**: Turn-based combat with skill-based mechanics
- **Token Rewards**: Earn $QUEST tokens through gameplay
- **NFT Assets**: Collect unique characters, weapons, and items
- **Player Marketplace**: Trade assets with other players
- **Guild System**: Form alliances and tackle group challenges
- **Tournaments**: Competitive PvP events with prize pools
- **Staking Mechanism**: Lock assets for additional rewards

### 🎮 Gameplay Loop
1. **Create Character** - Mint unique hero NFT
2. **Complete Tutorial** - Learn basic mechanics
3. **Accept Missions** - Choose from available quests
4. **Battle Enemies** - Turn-based strategic combat
5. **Earn Rewards** - Receive tokens and experience
6. **Upgrade Assets** - Improve character and equipment
7. **Join Guild** - Collaborate with other players
8. **Compete in Tournaments** - Test skills against others

## 🏗️ Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Players      │    │   Game Client  │    │   Web Frontend │
│                │◄──►│   (Unity/WebGL)│◄──►│   (React)       │
│ 🎮📱💻       │    │                │    │                │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                      │                      │
         └──────────────────────┼──────────────────────┘
                                │
                    ┌─────────────────┐
                    │  Stellar       │
                    │  Blockchain     │
                    │  ⭐            │
                    └─────────────────┘
                                │
         ┌─────────────────┼─────────────────┐
         │                 │                 │
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│   Game Server   │ │   Asset Market  │ │   Tournament   │
│                │ │                │ │   Manager     │
│ 🎯🎲🏆       │ │ 💰🛒🔄       │ │ 🏆🎮🎯       │
└─────────────────┘ └─────────────────┘ └─────────────────┘
```

## 🛠️ Technology Stack

### Blockchain Layer
- **Stellar Network** - Fast, low-cost transactions
- **Soroban Platform** - Smart contract capabilities
- **Rust SDK** - Secure contract development

### Game Engine
- **Unity 2023** - Cross-platform game development
- **WebGL Build** - Browser-based gameplay
- **C# Scripts** - Game logic and mechanics

### Backend Services
- **Node.js** - Game server and API
- **Express.js** - RESTful API framework
- **MongoDB** - Player data and game state
- **Redis** - Real-time caching and sessions

### Frontend Applications
- **React** - Web interface and dashboard
- **TypeScript** - Type-safe development
- **Three.js** - 3D graphics rendering
- **Tailwind CSS** - Responsive styling

### Infrastructure
- **Docker** - Container orchestration
- **Kubernetes** - Scalable deployment
- **AWS/Google Cloud** - Cloud hosting
- **Cloudflare** - CDN and DDoS protection

## 📁 Project Structure

```
battlequest/
├── 📋 README.md                    # Project overview
├── 📄 LICENSE                      # MIT license
├── 📝 CONTRIBUTING.md              # Contribution guidelines
├── 📜 CODE_OF_CONDUCT.md           # Community standards
├── 📦 package.json                # Workspace configuration
├── 🦀 Cargo.toml                  # Rust workspace
├── 🐳 docker-compose.yml           # Development environment
├── ⚙️ .env.example                # Environment template
├── 🔧 scripts/                    # Setup and deployment scripts
├── 📚 docs/                       # Documentation
├── 🧪 tests/                      # Testing framework
├── 📁 contracts/                  # Stellar smart contracts
│   ├── shared/                    # Shared types and utilities
│   ├── game-logic/               # Core game mechanics
│   ├── nft-minter/               # NFT creation and management
│   ├── token-economy/             # Token distribution and staking
│   └── tournament-manager/        # Competitive events
├── 🎮 game-client/               # Unity game engine
│   ├── Assets/                   # Game assets and prefabs
│   ├── Scripts/                  # C# game logic
│   ├── Scenes/                   # Game scenes and levels
│   └── Build/                    # WebGL builds
├── 🔌 backend/                    # Node.js microservices
│   ├── api-gateway/              # Main API server
│   ├── game-logic/               # Game mechanics service
│   ├── asset-market/              # NFT marketplace
│   ├── tournament-service/         # Event management
│   └── matchmaking/              # Player matching
├── 🎨 web-frontend/               # React applications
│   ├── game-portal/              # Main game interface
│   ├── marketplace/               # Asset trading platform
│   ├── guild-hub/                # Guild management
│   └── tournament-arena/         # Competition interface
├── 🌐 infrastructure/              # Kubernetes configs
└── 🤖 .github/                   # CI/CD and templates
```

## 🚀 Getting Started

### Prerequisites
- **Node.js** 18+
- **Unity 2023** (for game development)
- **Rust** 1.70+
- **Docker** & Docker Compose
- **Git**

### Installation
```bash
# Clone the repository
git clone https://github.com/ChainNova-Labs/BattleQuest.git
cd BattleQuest

# Run setup script (Linux/macOS)
chmod +x scripts/setup.sh && ./scripts/setup.sh

# Or setup manually (Windows)
npm run setup:dev

# Start development environment
npm run dev
```

### Development Setup
```bash
# Install all dependencies
npm run install:all

# Start development environment
npm run dev

# Run tests
npm run test

# Build for production
npm run build

# Deploy to staging
npm run deploy:staging
```

## 🎮 Game Mechanics

### Character System
- **Classes**: Warrior, Mage, Archer, Rogue, Healer
- **Attributes**: Strength, Intelligence, Agility, Vitality
- **Skills**: Class-specific abilities and combos
- **Experience**: Level progression and skill unlocks

### Combat System
- **Turn-based**: Strategic decision-making
- **Elemental**: Fire, Water, Earth, Air mechanics
- **Status Effects**: Buffs, debuffs, and DOTs
- **Critical Hits**: RNG-based damage multipliers

### Mission Types
- **Story Quests**: Main narrative progression
- **Side Quests**: Optional challenges and rewards
- **Daily Missions**: Repeatable content
- **Guild Raids**: Cooperative boss battles
- **PvP Arenas**: Player vs player combat

### Economy System
- **$QUEST Token**: Primary game currency
- **NFT Assets**: Characters, weapons, items
- **Staking Rewards**: Lock tokens for APY
- **Marketplace Fees**: Trading and transaction costs

## 🧪 Testing

```bash
# Run all tests
npm run test

# Run specific test suites
npm run test:contracts    # Smart contracts
npm run test:backend      # Backend services
npm run test:frontend     # Web applications
npm run test:game         # Unity integration tests

# Run with coverage
npm run test:coverage

# Run E2E tests
npm run test:e2e
```

## 🚀 Deployment

### Docker
```bash
# Build and run all services
docker-compose up -d

# View logs
docker-compose logs -f

# Stop services
docker-compose down
```

### Kubernetes
```bash
# Deploy to staging
./scripts/deploy.sh --env staging

# Deploy to production
./scripts/deploy.sh --env production --version v1.0.0
```

## 📊 Applications

### Game Portal
- **URL**: http://localhost:3100
- **Features**: Character management, mission board, inventory
- **Tech**: Unity WebGL, React wrapper

### Marketplace
- **URL**: http://localhost:3200
- **Features**: NFT trading, price history, bidding
- **Tech**: React, Web3 integration

### Guild Hub
- **URL**: http://localhost:3300
- **Features**: Guild creation, member management, raids
- **Tech**: React, real-time chat

### Tournament Arena
- **URL**: http://localhost:3400
- **Features**: Event registration, leaderboards, live matches
- **Tech**: React, WebSocket streaming

## 📖 Documentation

- **Getting Started**: [docs/getting-started/](docs/getting-started/)
- **Game Design**: [docs/game-design/](docs/game-design/)
- **API Reference**: [docs/api/](docs/api/)
- **Smart Contracts**: [docs/contracts/](docs/contracts/)
- **Deployment**: [docs/deployment/](docs/deployment/)

## 🤝 Contributing

We welcome contributions! Please read our [Contributing Guide](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md).

### How to Contribute
1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- **Stellar Development Foundation** - Blockchain infrastructure
- **Unity Technologies** - Game engine platform
- **Open Source Community** - Tools and libraries

## 📞 Contact

- **Issues**: [GitHub Issues](https://github.com/ChainNova-Labs/BattleQuest/issues)
- **Discussions**: [GitHub Discussions](https://github.com/ChainNova-Labs/BattleQuest/discussions)
- **Email**: info@battlequest.io
- **Discord**: [Join our community](https://discord.gg/battlequest)

---

**🎮 Building the future of Web3 gaming, one quest at a time!**
