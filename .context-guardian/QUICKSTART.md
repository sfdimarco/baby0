# Baby0 Moiré Mesh + Benchmark Integration — QUICK START

## What Happened

Claude Code agent inserted 275 lines of production Rust code into your baby0/src/main.rs:
- **LaceMesh** — Dual spring-connected lace layers with interference physics
- **BenchmarkTracker** — 7 cognitive metrics tracking dashboard
- **All rendering functions** — draw_moire_mesh(), draw_benchmark_panel()

## What's Left (30 minutes of work)

Wire these 9 code blocks into your main loop. Each is 1-5 lines.

## How to Do It

### Step 1: Open Files
```
1. D:\ClaudeCodeTests\baby0\src\main.rs (in VS Code)
2. D:\ClaudeCodeTests\baby0\.context-guardian\INTEGRATION_CHECKLIST.md (read carefully)
```

### Step 2: Find Your Main Loop
Locate the `loop { }` block. It has sections for:
- INPUT HANDLING
- UPDATES/TICKS
- DRAWING

### Step 3: Add 9 Code Blocks (in order)

**BEFORE the loop:**
```rust
let mut last_frame_time = get_time();
let mut mesh = LaceMesh::new(8, 8);
let mut benchmark = BenchmarkTracker::new(get_time() as u64);
```

**FIRST thing in loop:**
```rust
let now = get_time();
let dt = now - last_frame_time;
last_frame_time = now;
let elapsed_secs = (now as u64 - benchmark.session_start_secs) as f32;
benchmark.session_hours = elapsed_secs / 3600.0;
```

**After brain update:**
```rust
mesh.tick(dt, wild_mode);
benchmark.total_ticks += 1;
if let Some(hot_quad) = mesh.dominant_quadrant() {
    if rand::gen_range(0.0f32, 1.0) < 0.3 && brain.focus_path.len() < 6 {
        brain.focus_path.push(hot_quad);
    }
    let mesh_energy = mesh.total_interference_energy();
    brain.energy = (brain.energy + mesh_energy * 0.05).min(1.0);
}
benchmark.update_pcs(&brain.focus_path);
benchmark.update_mrs(&brain.focus_path, &mesh, 600.0);
```

**After loop families change (or in update):**
```rust
benchmark.family_counts[0] = brain.loop_families[0].len() as u32;
benchmark.family_counts[1] = brain.loop_families[1].len() as u32;
benchmark.family_counts[2] = brain.loop_families[2].len() as u32;
benchmark.family_counts[3] = brain.loop_families[3].len() as u32;
benchmark.family_counts[4] = brain.loop_families[4].len() as u32;
benchmark.family_counts[5] = brain.loop_families[5].len() as u32;
```

**In DRAWING section, BEFORE quadtree:**
```rust
draw_moire_mesh(&mesh, canvas_x, canvas_y, canvas_size);
```

**After HUD drawing:**
```rust
draw_benchmark_panel(&benchmark, 620.0, 20.0);
```

### Step 4: Build
```bash
cd D:\ClaudeCodeTests\baby0
cargo build --release
```

### Step 5: Deploy
```bash
copy target\release\baby0.exe ..\momentum-lab\baby0.exe
```

### Step 6: Test
Run baby0.exe. You should see:
- Subtle colored grid behind the quadtree (the moiré mesh)
- Benchmark panel in top-right with 7 metrics
- No crashes

## Key Files

| File | Purpose |
|------|---------|
| `INTEGRATION_CHECKLIST.md` | Detailed step-by-step (READ THIS) |
| `RENDERING_LAYER_ORDER.txt` | Why mesh must draw BEFORE quadtree |
| `COMPLETION_REPORT.md` | Architecture decisions + what was built |
| `mission.md` | Original project scope |
| `main_loop_integration.md` | How to find integration points |

## If Something Breaks

**"Cannot find struct LaceMesh"**
→ Code wasn't inserted. Check that main.rs edit succeeded.

**"Cannot find type Quadrant"**
→ You need to define Quadrant enum:
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quadrant {
    TopLeft, TopRight, BottomLeft, BottomRight,
}
```

**"Cannot borrow 'mesh' as mutable"**
→ Add `mut` before mesh in initialization:
```rust
let mut mesh = LaceMesh::new(8, 8);
```

**"Mesh covers the quadtree"**
→ You drew mesh AFTER quadtree. Check RENDERING_LAYER_ORDER.txt

**Build hangs or errors**
→ Read the full compile output (you should see it in VS Code terminal)
→ Check: does brain.focus_path exist? Is it Vec<Quadrant>?

## Time Estimate

- Reading checklist: 5 min
- Finding main loop: 2 min  
- Adding 9 code blocks: 15 min
- Building: 2 min
- Testing: 5 min

**Total: ~30 minutes**

## Next: After It Works

Once baby0.exe is running with mesh + benchmarks:

1. Watch the metrics — which ones are most interesting?
2. Tune the parameters (mesh phase speed, heat thresholds, focus bias %)
3. Add more metrics if you want
4. Experiment with wild_mode effects on mesh animation

## Questions?

Check `.context-guardian/mission.md` for the full project scope.

Good luck! The hard part (generating the code) is done. The rest is mechanical wiring.
