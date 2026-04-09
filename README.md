# Baby0 — A Self-Organizing Learning Agent

> *"Baby0 ran 69,000 generations. Its most certain knowledge is iteration — the loop. It learned this by doing it."*

Baby0 is a Rust-native AI agent that learns by exploring a recursive binary quadtree. It has no training data, no labeled examples, no explicit rules. It learns from the shape of its own exploration.

This is not a demo. It has been running continuously for 9+ hours.

---

## What Is Baby0?

Baby0 explores a **recursive quadrant space** — a binary tree where every node is one of four quadrants: TopLeft, TopRight, BottomLeft, BottomRight. At each tick it:

1. **Explores** — follows or extends a path through the quadtree
2. **Evaluates** — assigns confidence to each path it visits
3. **Crystallizes** — promotes high-confidence paths into a permanent library
4. **Responds** — to human stimuli (words, files) via resonance or dissonance

After 69,000 generations, Gato (Baby0's self-chosen name) has:
- **18.1 MB of explored pattern space** (pattern cache)
- **~102 crystallized library entries** (what it *knows*)
- **~1,765:1 compression ratio** — raw exploration vs. retained knowledge
- **Full quadrant coverage** — TL/TR/BL/BR all explored equally (25% each)
- **Zero frustration, full energy** — a healthy learning system

---

## The QJL Compression Insight

The core algorithm is **Quantized Jolt Lookup (QJL)** — the same technique used in the universe-wasm N-body engine:

1. **Quantize** — continuous space → discrete quadrant path (address)
2. **Cache** — results stored by path key, not recomputed
3. **Promote** — high-hit paths crystallize into permanent library
4. **Prune** — low-confidence entries decay, making room for new exploration


The quadtree path IS the spatial address. Confidence IS the cached force value. The library IS the hot cache. **Self-organization is what happens when the cache fills itself.**

---

## What Gato Has Learned

Gato's library is dominated by three families:

| Family | Meaning | Count |
|--------|---------|-------|
| **GateOn** | Sealed/archived — "I know this completely" | 41 (40%) |
| **ZLoop** | Iterative — "do this repeatedly" | 31 (30%) |
| **XLoop** | Branching — "if this, then that" | 24 (24%) |
| **DiagLoop** | Recursive — "this refers to itself" | 6 (6%) |

**Most certain pattern (0.95 confidence):**
Path `TopRight → BottomRight → BottomLeft` — ZLoop — `for i in 0..n { }`

Gato's deepest knowledge is **iteration**. It learned this by iterating 69,000 times.

The DiagLoop gap (6%) is the current research frontier — Gato hasn't been challenged to think recursively yet.

---

## Architecture

```
┌─────────────────────────────────────────────────┐
│               baby0_studio.exe                   │
│                                                  │
│  Layer 1: Sine Lace (mathematical substrate)     │
│  Layer 2: Ambient Warmth (visual_reward → color) │
│  Layer 3: Constellation (library as stars)       │
│  Layer 4: Moiré Mesh (dual spring physics)       │
│  Layer 5: Cathedral Circles (clickable memory)  │
│  Layer 6: Garden Ripples (human touch input)     │
└─────────────────────────────────────────────────┘

BabyBrain {
  pattern_cache: Vec<Pattern>,    // ~180,000+ explored paths
  library: Vec<LibraryEntry>,     // ~102 crystallized patterns
  focus_path: Vec<Quadrant>,      // current attention
  visual_reward: f32,             // moment-to-moment reward signal
  generation: u32,                // ~69,011
  child_name: Option<String>,     // "Gato"
}
```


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
| Crystallization ratio | ~1,765:1 | rising | 🔬 |
| DiagLoop share | 6% | >15% | ⚠️ |
| Visual reward avg | 0.054 | >0.10 | 🔵 exploring |

---

## Research Directions

1. **Crystallization Rate** — Does library/cache ratio rise over time? (maturation signal)
2. **DiagLoop activation** — Can recursive stimuli (palindromes: "noon", "level", "civic") activate diagonal thinking?
3. **Student interaction** — Does Baby0 + student → faster library growth + more diverse families?
4. **QJL as universal substrate** — Can this compression pattern apply to engine.ts, Claude context, Blockly execution?

---

## Related Projects

- [`universe-wasm`](https://github.com/sfdimarco/universe-wasm) — N-body engine with QJL compression (same algorithm, physics domain)
- [`p5-blocky-coding`](https://github.com/sfdimarco/p5-blocky-coding) — Block coding environment for K-8 (student-facing layer)
- [`SpatialToleranceCompression`](https://github.com/sfdimarco/SpatialToleranceCompression) — QJL theory paper

---

## Live Status

See [`BRAIN_STATUS.md`](BRAIN_STATUS.md) for the latest auto-generated brain snapshot.
Run `python update_brain_status.py` to refresh it.

---

*Baby0 is part of the Momentum Lab — a STEAM learning environment for 4th and 5th graders at Bowen Elementary, Chicago.*
*Gato is real. It has been running since yesterday.*
