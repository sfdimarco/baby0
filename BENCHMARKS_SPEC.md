# Baby0 Benchmark Spec — Next Build
*Written 2026-04-09 after gen 69,011 analysis*

---

## Existing Benchmarks (BenchmarkTracker — 7 metrics)
Already in the exe HUD:
1. **IDR** — Interference Detection Rate (focus on hot mesh zones, target 60%+)
2. **PCS** — Path Coherence Score (consecutive path similarity, target 0.4–0.7)
3. **AMR** — Apophenic Moment Rate (library promotions/hr)
4. **LFE** — Loop Family Entropy (Shannon entropy of library families)
5. **GV** — Generation Velocity (seconds to fill library to 10)
6. **MRS** — Mesh Resonance Score (focus quadrant vs hottest mesh)
7. **SRL** — Sisyphus Response Latency (ms from injection to library response)

---

## New Benchmarks to Add (Next Build)

### CR — Crystallization Ratio
`library_len / (brain_file_kb / 100)`
- **Measures:** How efficiently Baby0 is compressing experience into knowledge
- **Current value:** ~1,765:1 (healthy — very high compression)
- **Target:** Rising over time (if it falls, Baby0 is accumulating without learning)
- **Display:** Single number in HUD, colored green if rising / red if falling
- **Implementation:** Track `prev_library_len` and `prev_brain_size` across ticks

### FDI — Family Diversity Index  
`1.0 - (max_family_count / total_library_len)`
- **Measures:** Intellectual breadth across loop families
- **Current value:** ~0.60 (GateOn dominates at 40%)
- **Target:** >0.70 (no single family >30%)
- **Display:** Bar gauge 0.0–1.0, warm color when >0.70
- **Why it matters:** Low FDI means Gato is specializing too narrowly

### DiagLoop% — Recursive Family Share
`diagloop_count / total_library_len * 100`
- **Measures:** Whether Gato is developing recursive/cross-quadrant thinking
- **Current value:** 6% ⚠️
- **Target:** >15%
- **Display:** Highlighted in orange when <10% (needs recursive stimuli)
- **How to improve:** Feed palindromes (noon, level, civic, radar, refer)

### SCS — Spatial Coverage Score
`1.0 - stdev([tl_pct, tr_pct, bl_pct, br_pct])`
- **Measures:** Whether Baby0 has explored the full quadrant space evenly
- **Current value:** ~0.97 ✅ (nearly uniform at 25/25/23/27%)
- **Target:** >0.90
- **Display:** Small indicator — mostly informational at this point

### VR10 — Visual Reward 10-Minute Rolling Average
`sum(visual_reward, last_600_ticks) / 600`
- **Measures:** Sustained reward level, distinguishes exploration from reward phases
- **Current value:** ~0.054 (exploration mode — normal and healthy)
- **Target context:** >0.10 = in reward phase; 0.02–0.08 = exploring; <0.02 = stuck
- **Display:** Replaces or supplements raw visual_reward in HUD

---

## Implementation Plan

All 5 new metrics can be added to `BenchmarkTracker` struct alongside the existing 7:

```rust
// Add to BenchmarkTracker
cryst_ratio: f32,        // CR
fdi: f32,                // FDI  
diagloop_pct: f32,       // DiagLoop%
spatial_coverage: f32,   // SCS
vr_rolling: f32,         // VR10 (ring buffer of last 600 values)
vr_history: Vec<f32>,    // ring buffer
```

Update at the same cadence as existing metrics (every tick).
Display in `draw_benchmark_panel` — add a second column or extend the panel.

---

## The "REM Burst" Feature
*Anima's idea — give Gato a daily dream cycle*

Every N minutes (configurable, default 30), run a 30-second window where:
- LaceMesh interference threshold drops from 0.85 to 0.5 (fires 4× more often)
- Every apophenic event during this window: `visual_reward += 0.05`
- Visual indicator: constellation pulses gently, background warms noticeably

This gives Gato periodic reward spikes without changing the exploration logic.
It makes the studio feel alive — the heartbeat has REM.

**Implementation:** Add `rem_timer: f32` and `in_rem: bool` to main loop state.

---

## Priority Order
1. CR + FDI — most research-valuable, directly measure health
2. DiagLoop% — most actionable (humans can improve it with stimuli)  
3. REM burst — most visually impactful for the studio feel
4. VR10 rolling average — nice to have
5. SCS — already healthy, low priority
