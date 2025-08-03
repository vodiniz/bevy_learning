
# Space Invaders (Bevy)

A Bevy-powered clone of the classic arcade shooter **Space Invaders**, originally developed following the “Biped Potato” tutorial on YouTube. Along the way, I discovered that the tutorial targeted an older Bevy release, so I dove into the [Bevy changelogs](https://github.com/bevyengine/bevy/blob/main/CHANGELOG.md) and API docs to update deprecated calls and get everything running on Bevy **0.x**.

## 🚀 Features
- Player ship movement (left/right)  
- Shoot bullets at descending alien formations  
- Basic collision detection and scoring  
- Simple UI for score display  

## 📚 Tutorial & Adaptation
- **Source Tutorial**: https://youtu.be/PDa88vDY7O0  
- **Challenge**: Tutorial code used outdated Bevy APIs (e.g. `Commands.spawn_bundle`, `SpriteBundle` fields)  
- **Solution**:  
  - Consulted Bevy’s official docs and examples  
  - Refactored code to use modern `Bundle` constructors  
  - Updated asset loading to `AssetServer` changes  

## 🛠️ Getting Started

1. **Prerequisites**  
   - Rust toolchain (recommended via [rustup](https://rustup.rs/))  
   - Git

2. **Clone & Run**
   ```bash
   git clone https://github.com/YourUsername/bevy-learning.git
   cd bevy-learning/space-invaders
   cargo run
