# Castle Defense 3D

A 3D tower defense game built with Rust and the Bevy game engine.

<img width="1675" height="973" alt="image" src="https://github.com/user-attachments/assets/dabebbe8-abe1-4237-9575-d6c6d1860a88" />


## 🎮 How to Play

### Objective
Defend your castle from waves of enemies by strategically placing towers along their path.

### Controls
- **Left Click**: Build a tower ($60 each)
- **A/D Keys**: Rotate camera around the battlefield
- **SPACE**: Cheat code - add $100 (for testing)
- **ESC**: Quit game

### Game Mechanics

#### Towers
- **Cost**: $60 per tower
- **Damage**: 30 HP per shot
- **Range**: 6 units
- **Cooldown**: 0.8 seconds between shots
- **Placement**: Click on green tiles (not on the brown path)

#### Enemies
- **Health**: 80 HP (increases by 15% each wave)
- **Speed**: 3 units/second
- **Reward**: $15 per enemy defeated
- **Path**: Follows the brown dirt path to your castle

#### Castle
- **Health**: 1000 HP
- **Damage taken**: 60 HP per enemy that reaches it
- **Game over**: When health reaches 0

#### Waves
- **Wave 1**: 8 enemies
- **Subsequent waves**: 20% more enemies than previous wave
- **Enemy strength**: Increases with each wave

### Strategy Tips

1. **Build early**: Place towers near the start of the path for maximum damage
2. **Block chokepoints**: The path has narrow sections - exploit them
3. **Save money**: Don't spend all your money immediately
4. **Plan ahead**: Consider where the path turns for optimal tower placement

## 🚀 Running the Game

### Prerequisites
- Rust (latest stable version)
- Cargo package manager

### Installation & Launch
```bash
# Clone or download the project
cd castle-defense-macroquad

# Run the game
cargo run
```

### First Run
The first compilation may take several minutes as Bevy dependencies are built. Subsequent runs will be much faster.

## 🎨 Features

- **3D Graphics**: Fully 3D environment with proper lighting and shadows
- **Dynamic Camera**: Rotating camera system for better battlefield overview
- **Real-time Combat**: Towers automatically target and shoot at enemies
- **Progressive Difficulty**: Each wave becomes more challenging
- **Visual Feedback**: Damage numbers and health tracking
- **Intuitive UI**: Clear display of health, money, and wave information

## 🛠️ Technical Details

- **Engine**: Bevy 0.14
- **Language**: Rust
- **Graphics**: 3D PBR rendering with shadows
- **Performance**: Optimized for smooth 60+ FPS gameplay

## 🎯 Game Design

This tower defense game focuses on:
- Strategic tower placement
- Resource management (money)
- Progressive difficulty scaling
- Clean, readable 3D graphics
- Responsive controls

## 📝 Development Notes

The game uses modern Bevy ECS architecture with:
- Component-based entity system
- System-based game logic
- Resource management for game state
- Event-driven input handling

Enjoy defending your castle! 🏰⚔️
