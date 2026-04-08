# Main Loop Integration Guide

## Location in main()

Find the main loop (the `loop {` block). It likely contains:
- Input handling
- Cognitive tick (brain updates)
- Drawing calls (clear_background, draw_quadtree, etc.)

## Changes Required:

### 1. BEFORE the loop, add time tracking:

```rust
let mut last_frame_time = get_time();
let mut mesh = LaceMesh::new(8, 8);
let mut benchmark = BenchmarkTracker::new(get_time() as u64);
```

### 2. AT THE START of each loop iteration, compute dt:

```rust
let now = get_time();
let dt = now - last_frame_time;
last_frame_time = now;

// Track session hours
let elapsed_secs = (now as u64 - benchmark.session_start_secs) as f32;
benchmark.session_hours = elapsed_secs / 3600.0;
```

### 3. AFTER cognitive tick (after brain updates), tick the mesh:

```rust
// Update mesh (every frame)
mesh.tick(dt, wild_mode);
benchmark.total_ticks += 1;

// Mesh-to-brain integration: 30% chance focus pulled toward hottest mesh quadrant
if let Some(hot_quad) = mesh.dominant_quadrant() {
    if rand::gen_range(0.0f32, 1.0) < 0.3 {
        if brain.focus_path.len() < 6 {
            brain.focus_path.push(hot_quad);
        }
    }
    // Mesh energy boosts baby's energy slightly
    let mesh_energy = mesh.total_interference_energy();
    brain.energy = (brain.energy + mesh_energy * 0.05).min(1.0);
}

// Update benchmark metrics
benchmark.update_pcs(&brain.focus_path);
benchmark.update_mrs(&brain.focus_path, &mesh, CANVAS_SIZE);
```

### 4. IN DRAWING SECTION, add mesh rendering BEFORE quadtree:

The order is CRITICAL:
1. clear_background (background color)
2. **draw_moire_mesh(&mesh, canvas_x, canvas_y, CANVAS_SIZE);** ← MESH FIRST
3. draw_quadtree and other canvas elements
4. draw_hud and text

### 5. AFTER HUD, add benchmark panel:

```rust
draw_benchmark_panel(&benchmark, 620.0, 20.0);  // Adjust coords as needed
```

### 6. Update loop family counts (when families are created/destroyed):

Somewhere in the brain update logic, sync:

```rust
benchmark.family_counts[0] = brain.loop_families[0].len() as u32;  // GateOff
benchmark.family_counts[1] = brain.loop_families[1].len() as u32;  // YLoop
benchmark.family_counts[2] = brain.loop_families[2].len() as u32;  // XLoop
benchmark.family_counts[3] = brain.loop_families[3].len() as u32;  // DiagLoop
benchmark.family_counts[4] = brain.loop_families[4].len() as u32;  // ZLoop
benchmark.family_counts[5] = brain.loop_families[5].len() as u32;  // GateOn
```

### 7. Track promotions (when library entries are added):

When a library entry is promoted (added to library):

```rust
// If promotion is SPONTANEOUS:
benchmark.spontaneous_promotions += 1;

// If promotion is INJECTED (from sisyphus):
benchmark.injected_promotions += 1;
benchmark.last_injection_ts = get_time() as u64;
benchmark.last_srl_ms = /* time since injection triggered */;
```

### 8. Track generation velocity (when library fills to 10):

When library reaches 10 entries:

```rust
let gen_time = (get_time() as u64 - benchmark.gen_start_secs) as f64;
benchmark.gen_velocities.push(gen_time);
// Reset for next generation
benchmark.gen_start_secs = get_time() as u64;
```

## Constants to Define (if not already):

```rust
const CANVAS_SIZE: f32 = 600.0;  // Adjust to match existing canvas dimensions
```

## Important Notes:

- `wild_mode` variable should already exist in your codebase (pet mode toggle)
- `brain.focus_path` should be a `Vec<Quadrant>`
- `brain.energy` should be 0.0-1.0
- `brain.loop_families` is likely a Vec of 6 LoopFamily collections
- Mesh ticks EVERY frame with dt (not just on cognitive ticks)
- Benchmark tracking is session-only (not saved to brain.json)
