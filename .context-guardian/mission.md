# 🧭 MISSION — BabyGeo0 Session A: Sound Layer

## Goal
Add bell tone synthesis to baby0.exe so apophenic moments (cyan events) play a bell tone matching the dominant quadrant's synesthetic color-frequency mapping.

## Scope
IN: Adding sound to D:\ClaudeCodeTests\baby0\src\main.rs and Cargo.toml
OUT: .geoi format (Session B), UI generation (Session C), web Momentum Lab

## Success Criteria
- [ ] macroquad_audio added to Cargo.toml (correct version, compatible with macroquad 0.4)
- [ ] 4 bell PCM buffers generated at startup: TL=C4(261Hz), TR=E4(329Hz), BL=G4(392Hz), BR=C5(523Hz)
- [ ] Bell plays on apophenic event — dominant quadrant of event determines which bell
- [ ] Depth (2-8) modulates overtone richness (deeper = more harmonics)
- [ ] exe compiles clean, copies to D:\ClaudeCodeTests\momentum-lab\baby0_council_v2.exe

## Constraints
- Do NOT overwrite brain.json
- Do NOT change existing BabyBrain, LaceMesh, BenchmarkTracker structures
- Keep existing Cargo.toml deps (macroquad 0.4, serde, serde_json, rand 0.8)
- macroquad_audio must be compatible — verify version before writing code
- If macroquad_audio is incompatible, fall back to rodio crate

## Key Files
- D:\ClaudeCodeTests\baby0\src\main.rs — single-file Rust program, ~1305 lines
- D:\ClaudeCodeTests\baby0\Cargo.toml — current deps
- D:\ClaudeCodeTests\momentum-lab\baby0_council_v2.exe — deploy target

## RainbowBrain Alignment
The four bell frequencies ARE the four quadrant colors:
- TL Red = C4 (261.63 Hz) — low, rooted, 1=Red
- TR Blue = E4 (329.63 Hz) — cool, analytical, 2=Blue
- BL Yellow = G4 (392.00 Hz) — warm, mid-high, 3=Yellow
- BR Green = C5 (523.25 Hz) — clear, resolved, 4=Green
Color IS the frequency. Sound IS the color. This is the synesthetic alignment.

## Original User Request
"looks good use /context-guardian and subagents to make the work collaborative I also feel like /rainbowbrain is going to be big here because this is a synesthetic challenge and aligning this system with mook will make it sing"
