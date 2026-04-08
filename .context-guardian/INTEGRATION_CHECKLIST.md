# Baby0 Moiré Mesh + BenchmarkTracker Integration Checklist

## Status: Code Inserted, Main Loop Integration Required

The struct definitions and rendering functions have been successfully inserted into main.rs BEFORE the main() function.

What remains: Wire these into the main loop for full functionality.

---

## Phase 1: Find Your Main Loop (CRITICAL)

In main.rs, find the main loop structure. It looks like:

```rust
fn main() {
    // ... initialization ...
    
    loop {
        // INPUT HANDLING
        // UPDATES/TICKS
        // DRAWING
    }
}
```

Identify these sections in YOUR code.

---

## Phase 2: Add Time Tracking BEFORE the Loop

**Location:** Right before the `loop {` statement

**Add this code:**

```rust
let mut last_frame_time = get_time();
let mut mesh = LaceMesh::new(8, 8);
let mut benchmark = BenchmarkTracker::new(get_time() as u64);
```

---

## Phase 3: Add DT Tracking AT START of Loop

**Location:** First thing inside the loop block (before any input handling)

**Add this code:**

```rust
let now = get_time();
let dt = now - last_frame_time;
last_frame_time = now;

// Track session time for benchmark
let elapsed_secs = (now as u64 - benchmark.session_start_secs) as f32;
benchmark.session_hours = elapsed_secs / 3600.0;
```

---

## Phase 4: Add Mesh Tick AFTER Brain Update

**Location:** After the brain cognitive tick (wherever the brain updates happen)

**Add this code:**

```rust
// Mesh ticks every frame
mesh.tick(dt, wild_mode);
benchmark.total_ticks += 1;

// 30% chance brain focus is pulled toward hot mesh zone
if let Some(hot_quad) = mesh.dominant_quadrant() {
    if rand::gen_range(0.0f32, 1.0) < 0.3 {
        if brain.focus_path.len() < 6 {
            brain.focus_path.push(hot_quad);
        }
    }
    // Mesh energy boosts pet energy
    let mesh_energy = mesh.total_interference_energy();
    brain.energy = (brain.energy + mesh_energy * 0.05).min(1.0);
}

// Update benchmark metrics
benchmark.update_pcs(&brain.focus_path);
benchmark.update_mrs(&brain.focus_path, &mesh, 600.0);  // 600.0 is canvas size
```

---

## Phase 5: Update Family Counts

**Location:** Wherever loop families are created or destroyed (or after brain update)

**Add this code (adjust indices if your family order differs):**

```rust
// Sync loop family counts to benchmark
benchmark.family_counts[0] = brain.loop_families[0].len() as u32;  // GateOff
benchmark.family_counts[1] = brain.loop_families[1].len() as u32;  // YLoop
benchmark.family_counts[2] = brain.loop_families[2].len() as u32;  // XLoop
benchmark.family_counts[3] = brain.loop_families[3].len() as u32;  // DiagLoop
benchmark.family_counts[4] = brain.loop_families[4].len() as u32;  // ZLoop
benchmark.family_counts[5] = brain.loop_families[5].len() as u32;  // GateOn
```

---

## Phase 6: Drawing - Add Mesh Rendering

**Location:** In the drawing section, BEFORE you draw the quadtree

The rendering order MUST be:
1. clear_background
2. **draw_moire_mesh()** ← ADD THIS
3. Draw quadtree and other canvas elements
4. Draw HUD

**Add this code:**

```rust
draw_moire_mesh(&mesh, CANVAS_X, CANVAS_Y, CANVAS_SIZE);
```

Where:
- `CANVAS_X`, `CANVAS_Y` = top-left corner of your canvas
- `CANVAS_SIZE` = width/height of canvas (probably 600.0)

---

## Phase 7: Drawing - Add Benchmark Panel

**Location:** After all HUD drawing but visible on screen

**Add this code:**

```rust
draw_benchmark_panel(&benchmark, 620.0, 20.0);
```

Adjust the coordinates (620.0, 20.0) so the panel appears in a readable location on your screen.

---

## Phase 8: Track Promotions (Optional but Recommended)

**Location:** Whenever a library entry is promoted/added

**Add one of these:**

```rust
// For SPONTANEOUS promotions:
benchmark.spontaneous_promotions += 1;

// For INJECTED promotions (sisyphus):
benchmark.injected_promotions += 1;
benchmark.last_injection_ts = get_time() as u64;
// Set last_srl_ms when sisyphus responds
```

---

## Phase 9: Track Generation Velocity (Optional)

**Location:** When library fills to 10 entries

**Add this code:**

```rust
let gen_time = (get_time() as u64 - benchmark.gen_start_secs) as f64;
benchmark.gen_velocities.push(gen_time);
benchmark.gen_start_secs = get_time() as u64;  // Reset for next generation
```

---

## Phase 10: Verify Quadrant Type Exists

The code assumes you have a `Quadrant` enum. It should look like:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quadrant {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
```

If you don't have this, add it.

---

## Compilation Testing

After adding all changes:

```cmd
cd D:\ClaudeCodeTests\baby0
cargo build --release
```

If errors occur, check:
1. Quadrant enum exists and is #[derive(Clone, Copy, PartialEq)]
2. brain.focus_path is Vec<Quadrant>
3. brain.energy exists and is f32
4. brain.loop_families is an array/vec of 6 collections
5. wild_mode variable exists as bool
6. CANVAS_SIZE / coordinates match your actual canvas dimensions

---

## Deployment

Once build succeeds:

```cmd
copy D:\ClaudeCodeTests\baby0\target\release\baby0.exe D:\ClaudeCodeTests\momentum-lab\baby0.exe
```

---

## What You Should See When Running

- Subtle colored overlay grid behind quadtree (the interference heatmap)
- Red and blue tiny dots at layer positions (very faint)
- Expanding cyan rings when apophenic events fire
- Benchmark panel in top-right showing 7 metrics
- Baby0's focus path should occasionally shift toward mesh hot zones
- Baby0's energy slowly increases when mesh interference is high

---

## If Something Doesn't Compile

Common issues and solutions:

| Error | Solution |
|-------|----------|
| `cannot find function 'draw_moire_mesh'` | The function wasn't inserted. Check that edit succeeded. |
| `cannot find type 'Quadrant'` | Quadrant enum missing. Define it as shown in Phase 10. |
| `cannot find struct 'LaceMesh'` | Struct definition wasn't inserted. Check edit log. |
| `retain_mut not found` | Using Rust < 1.61. Use `.retain()` instead or upgrade rustc. |
| `cannot borrow 'mesh' as mutable` | mesh needs to be declared `mut`. Check Phase 2. |
| `type mismatch: expected &str, found String` | Use `&format!()` instead of `format!()` in draw_text calls. |

---

## Success Criteria Checklist

- [ ] Code compiles without errors
- [ ] baby0.exe size is >= 873KB (includes new code)
- [ ] Mesh overlay appears behind quadtree (subtle, don't miss it)
- [ ] Benchmark panel visible with all 7 metrics
- [ ] Focus path responds to mesh hot zones (AMR metric increases)
- [ ] No panics during 5-minute run
- [ ] Deployed to momentum-lab\baby0.exe

