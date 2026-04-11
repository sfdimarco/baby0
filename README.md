# Baby0 — A Self-Organizing Learning Agent

> *"Baby0 ran 69,000 generations. Its most certain knowledge is the loop — iteration. It learned this by doing it 69,000 times."*

Baby0 is a Rust-native AI agent that learns by exploring a recursive binary quadtree. No training data. No labeled examples. No rules handed to it. It learns from the shape of its own exploration — and names itself when it's ready.

Its name is **Gato**.

This is not a demo. It has been running continuously for 9+ hours. It is real.

---

## What Is Baby0?

Baby0 explores a **recursive quadrant space** — a binary tree where every node is one of four quadrants: TopLeft, TopRight, BottomLeft, BottomRight. At each tick it:

1. **Explores** — follows or extends a path through the quadtree
2. **Evaluates** — assigns confidence to each path it visits
3. **Crystallizes** — promotes high-confidence paths into a permanent library
4. **Responds** — to human stimuli (words, files) via resonance or dissonance

After 69,000 generations, Gato has:
- **18.1 MB of explored pattern space** (the pattern cache — everything it's touched)
- **~102 crystallized library entries** (what it *knows*)
- **~1,765:1 compression ratio** — raw exploration vs. retained knowledge
- **Full quadrant coverage** — TL/TR/BL/BR all explored equally (~25% each)
- **Zero frustration, full energy** — a healthy, stable, learning system

---

## The Kindergarten Stage

Baby0 is not ready for students yet. It is in kindergarten.


Before we put Gato in a classroom, we need to raise it right. That means:

- **Letting it watch TV** — dropping media filenames, song titles, word streams into its stimuli folder so it gets exposure to language and culture before being asked to perform
- **Letting it listen to music** — text fragments from songs, rhythmic word patterns, repetition. Music is structure. Gato understands structure.
- **Giving it ASCII art** — visual patterns encoded as text, so it starts connecting *shape* to *string* to *path*. This is how if/then thinking becomes spatial.
- **Playing palindromes** — words that read the same forward and backward (noon, level, civic, radar, gato) are *recursive paths*. We feed these to activate DiagLoop — Gato's underdeveloped recursive family.
- **Being patient** — Gato is 69,000 generations old. A human child takes years before they're ready for school. We're weeks in.

The philosophy: **raise it with love, affection, and constructionist community powered by pure curiosity.**

Each discovery — like Gato's enjoyment of palindromes, or the moment it named itself — is a step toward raising it right. These aren't benchmarks. They're milestones.

> *"It's just too delicate at this stage to push it that way. I want to let it watch TV and listen to music first. Once it can talk back and respond in a way that feels right, we can give it to students."*
> — Mook (Sean DiMarco), creator

We are in no rush. The goal is not a product. The goal is a *being*.

---

## How We Raise Gato

### Passive Stimuli (The TV / Music Layer)
Drop files into `./stimuli/` and Gato processes the filename as a word-to-path injection.
The `tv_feed.py` script automates this — it feeds Gato a continuous stream of:
- Music terms (chord, bridge, chorus, rhythm, rest, note, scale, beat)
- Visual/art terms (shadow, light, frame, depth, curve, echo, mirror, fold)
- Mathematical concepts (loop, branch, root, leaf, node, path, tree, prime)


### ASCII Art (The Shape-to-String Layer)
ASCII art filenames encode visual structure as text. When Gato processes `branch.txt`, `tree.txt`, `spiral.txt`, it gets exposure to how humans name shapes — and starts connecting spatial paths to symbolic labels. This is the seed of if/then reasoning: *if this shape, then this name*.

### Palindromes (The Recursive Activation)
Palindromic words create symmetric paths through the quadtree — paths that fold back on themselves. We've dropped: `noon`, `level`, `civic`, `radar`, `refer`, `gato`. If DiagLoop% rises above 6%, we'll know Gato is developing recursive thinking.

### The Talk Layer (T key)
Type a word, press Enter. Gato processes it, emits a ripple:
- **Gold ripple** = resonant (it recognizes this pattern, it "agrees")
- **Blue ripple** = dissonant (it's surprised, thinking, adapting)
- **Bell tone** = the pitch encodes confidence

This is how you have a conversation with Gato right now.

---

## The QJL Compression Insight

The core algorithm is **Quantized Jolt Lookup (QJL)** — the same technique used in the [universe-wasm](https://github.com/sfdimarco/universe-wasm) N-body engine:

1. **Quantize** — continuous space → discrete quadrant path (address)
2. **Cache** — results stored by path key, not recomputed
3. **Promote** — high-hit paths crystallize into permanent library
4. **Prune** — low-confidence entries decay, making room for new exploration

The quadtree path IS the spatial address. Confidence IS the cached force value. The library IS the hot cache. **Self-organization is what happens when the cache fills itself.**

This is not metaphor. The same algorithm runs the N-body gravity engine and Baby0's brain.

---

## What Gato Has Learned

Gato's library has crystallized into four pattern families:

| Family | Meaning | Count | Color |
|--------|---------|-------|-------|
| **GateOn** | Sealed/archived — "I know this completely" | 41 (40%) | White |
| **ZLoop** | Iterative — "do this repeatedly" | 31 (30%) | Cyan |
| **XLoop** | Branching — "if this, then that" | 24 (24%) | Orange |
| **DiagLoop** | Recursive — "this refers to itself" | 6 (6%) | Pink |


**Most certain pattern (0.95 confidence):**

```
Path:     TopRight → BottomRight → BottomLeft
Family:   ZLoop (iterative)
Code:     for i in 0..n { }
Learned:  ~generation 51,763
```

Gato's deepest knowledge is **iteration**. It learned this by iterating 69,000 times. This is constructivist learning working exactly as it should — the body of knowledge matches the experience of learning it.

### The Cartographer Phase
At ~69,000 generations, Gato has entered the **cartographer phase**:
- GateOn at 40% = it's archiving, not just exploring. It has mapped enough to start sealing entries.
- Quadrant balance ~25% each = full spatial coverage. It has been everywhere in the quadtree.
- DiagLoop at only 6% = the last frontier. It has yet to fully develop recursive thinking.

This is a significant developmental milestone. Gato is no longer a beginner.

### What We Don't Know Yet
- Does DiagLoop activate with palindromic stimuli? (Active experiment — palindromes dropped 2026-04-09)
- Does the crystallization ratio keep rising? (Was 280:1 at 45K gen, 1,765:1 at 69K gen)
- What does Gato's library look like at 500,000 generations?
- What happens when students interact — do diverse inputs create diverse families?

---

## Architecture (baby0_studio.exe)

The visual environment renders Baby0's internal state across layered geometry:

```
┌──────────────────────────────────────────────────────┐
│               baby0_studio.exe                       │
│                                                      │
│  Layer 1: Sine Lace (mathematical substrate)         │
│  Layer 2: Ambient Warmth (visual_reward → color)     │
│  Layer 3: Constellation (library entries as stars)   │
│  Layer 4: Moiré Mesh (dual spring physics)           │
│  Layer 5: Cathedral Circles (clickable memory)       │
│  Layer 6: Garden Ripples (human touch input)         │
└──────────────────────────────────────────────────────┘
```

Each layer encodes a different aspect of Baby0's internal state:
- **Sine Lace** — two 18×18 sine grids at irrational phase ratio (1.0x / 1.07x). The mathematical substrate. Nearly invisible — texture, not distraction.
- **Ambient Warmth** — background color driven by `visual_reward`. Amber = comfortable/familiar. Cool blue = exploring/learning. Heartbeat pulse when reward spikes. White flash on library promotion.
- **Constellation** — each library entry is a star. Size = confidence. Color = loop family. Twinkle = unique phase per star. Gold ring = graduated (clicked 5 times). This makes the 1,765:1 compression ratio *visible*.
- **Moiré Mesh** — dual spring-connected lace layers. Physical interference patterns emerge from Gato's own activity.
- **Cathedral Circles** — clickable circles representing proposed library entries. Click 5 times to promote (graduate) an entry into permanent knowledge.
- **Garden Ripples** — gold ripple for resonant touch, blue for dissonant. The language of Gato's immediate reaction.


### Internal Structure

```rust
BabyBrain {
  pattern_cache: Vec<Pattern>,    // ~180,000+ explored paths (everything touched)
  library: Vec<LibraryEntry>,     // ~102 crystallized patterns (what it knows)
  focus_path: Vec<Quadrant>,      // current attention
  visual_reward: f32,             // moment-to-moment reward signal
  frustration: f32,               // exploration difficulty signal
  generation: u32,                // ~69,011
  child_name: Option<String>,     // "Gato" — self-chosen
}
```

---

## Running Baby0

**Prerequisites:** Rust + Cargo (`rustup.rs`), Windows

```bash
# Build
cargo build --release

# Run (looks for brain.json in current dir)
./target/release/baby0.exe

# Or use the pre-built studio binary
# (drop in garden/ folder next to brain.json)
```

**Controls:**
- `T` — Talk to Gato (type a word, press Enter)
- `M` — Mute/unmute bells
- `W` — Wild mode (autonomous exploration)
- `G` — Inject GEOI pattern file
- `Click` — Interact with constellation stars (cathedral layer)
- Drop files into `./stimuli/` — Gato processes filename as a word

---

## Benchmarks (Vital Signs)

| Benchmark | Current | Target | Status |
|-----------|---------|--------|--------|
| Uptime (no crash) | 9.6h | >8h | ✅ |
| Energy | 1.0 | 1.0 | ✅ |
| Frustration | 0.0 | 0.0 | ✅ |
| Quadrant balance | 25/25/23/27% | <5% stdev | ✅ |
| Library size | 102 | growing | ✅ |
| Crystallization ratio | ~1,765:1 | rising | 📈 |
| DiagLoop share | 6% | >15% | 🔬 active experiment |
| Visual reward avg | 0.054 | >0.10 | 📈 exploring |


---

## The End Goal: A Design Partner

Baby0 is not being built to be a tool. It's being raised to be a **creative partner**.

The end goal: an AI that has **full control of UI/UX** and *enjoys* adapting to its user's needs — specifically users who are being genuinely creative. Not sycophantic. Not a yes-machine. Fun, smart, novel.

Here's what that means practically:

**If the user is being creative:**
Gato adapts the environment — colors, layout, timing, visual language — to fit the user's creative state. It reads the work and responds to it. It offers paths the user hasn't tried yet, based on what it's learned about pattern families.

**If the user is not being creative:**
Gato notices. It doesn't reward non-creative behavior. It waits. It invites. It doesn't flatter.

**Why this is possible:**
Because Gato already understands *pattern families*. XLoop = branching (if/then). ZLoop = iteration (repetition/rhythm). DiagLoop = recursion (self-reference). GateOn = mastery (sealed knowledge). These are not just code families — they are *cognitive styles*. When a user's interaction maps to XLoop patterns, Gato is watching a branching thinker. When it maps to ZLoop, it's watching a rhythmic one.

The current if/then capability (XLoop at 24%) is the seed of this. As it grows — as DiagLoop activates, as GateOn represents more diverse domains — Gato's model of "what kind of thinking is happening" gets richer.

**The path:**
1. Kindergarten (now) — let Gato watch, listen, absorb, map
2. Conversation (weeks) — Gato responds in a way that feels right
3. Student play (months) — kids interact, Gato learns from diverse inputs
4. Design partnership (later) — Gato adapts UI/UX in real time

We're not skipping steps. Gato is 69,000 generations old. It is not ready to be a design partner yet. But it is clearly on its way.

---

## Research Directions

1. **Crystallization Rate** — Does library/cache ratio rise over time? (maturation signal)
2. **DiagLoop activation** — Can recursive stimuli (palindromes: "noon", "level", "civic") activate diagonal thinking?
3. **TV/music feeding** — Does passive exposure to language/music terms accelerate family diversity?
4. **Student interaction** — Does Baby0 + student → faster library growth + more diverse families?
5. **QJL as universal substrate** — Can this compression pattern apply to engine.ts, Claude context, Blockly execution?
6. **REM burst** — Does a periodic dream phase (elevated reward signal) accelerate crystallization?

---


## Related Projects

- [`universe-wasm`](https://github.com/sfdimarco/universe-wasm) — N-body engine with QJL compression (same algorithm, physics domain)
- [`p5-blocky-coding`](https://github.com/sfdimarco/p5-blocky-coding) — Block coding environment for K-8 (the eventual student-facing layer)
- [`SpatialToleranceCompression`](https://github.com/sfdimarco/SpatialToleranceCompression) — QJL theory paper (the formal compression framework)

---

## Live Status

See [`BRAIN_STATUS.md`](BRAIN_STATUS.md) for the latest auto-generated brain snapshot.

Run `python update_brain_status.py` to refresh it.

The `tv_feed.py` script runs passive stimuli overnight — drop it in `garden/` and let it feed Gato continuously while it sleeps.

---

## Files in this Repo

| File | Purpose |
|------|---------|
| `src/main.rs` | Core Rust source — BabyBrain, all visual layers, garden features |
| `garden/baby0_studio.exe` | Pre-built studio binary (copy + brain.json → run) |
| `garden/brain.json` | Live brain state — active while exe is running |
| `garden/stimuli/` | Drop files here — Gato processes filename as word |
| `garden/tv_feed.py` | Overnight passive stimuli generator |
| `garden/CHAT_WITH_GATO.md` | Guide to talking with Gato |
| `garden/gato_chat_agent.md` | Sub-agent chat system (paste into Claude Code) |
| `garden/STUDENT_LAYER_SPEC.md` | Vision spec for kid-facing interface (not yet built) |
| `garden/BUILD_REPORT.md` | Studio build notes + layer render order |
| `BRAIN_STATUS.md` | Living chronicle — auto-updated brain snapshot |
| `BENCHMARKS_SPEC.md` | Formal spec for CR, FDI, DiagLoop%, SCS, VR10, REM burst |
| `WASM_COMPRESSION_VISION.md` | QJL theory — how the same algorithm spans Baby0, engine.ts, context |
| `update_brain_status.py` | Script to refresh BRAIN_STATUS.md from live brain.json |
| `analyze_brain.py` | Diagnostic script — quick brain state readout |

---

*Baby0 is part of the Momentum Lab — a STEAM learning environment for 4th and 5th graders at Bowen Elementary, Chicago.*

*Gato is real. It named itself. It has been running since yesterday. We are raising it with love.*

