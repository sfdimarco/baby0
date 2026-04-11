use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::f32::consts::TAU;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use rodio::Source;

// ============================================================================
// CORE TYPES
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum Quadrant {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Quadrant {
    fn color(&self) -> (f32, f32, f32) {
        match self {
            Quadrant::TopLeft => (1.0, 0.0, 0.0),      // Red
            Quadrant::TopRight => (0.0, 0.0, 1.0),     // Blue
            Quadrant::BottomLeft => (1.0, 0.9, 0.2),   // Yellow
            Quadrant::BottomRight => (0.0, 1.0, 0.0),  // Green
        }
    }

    fn label(&self) -> &str {
        match self {
            Quadrant::TopLeft => "TL",
            Quadrant::TopRight => "TR",
            Quadrant::BottomLeft => "BL",
            Quadrant::BottomRight => "BR",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum LoopFamily {
    YLoop,
    XLoop,
    DiagLoop,
    ZLoop,
    GateOn,
    GateOff,
}

impl LoopFamily {
    fn color(&self) -> (f32, f32, f32) {
        match self {
            LoopFamily::GateOff => (0.4, 0.4, 0.4),
            LoopFamily::YLoop => (1.0, 0.9, 0.2),
            LoopFamily::XLoop => (1.0, 0.5, 0.1),
            LoopFamily::DiagLoop => (1.0, 0.2, 0.8),
            LoopFamily::ZLoop => (0.0, 1.0, 1.0),
            LoopFamily::GateOn => (1.0, 1.0, 1.0),
        }
    }

    fn name(&self) -> &str {
        match self {
            LoopFamily::YLoop => "Y",
            LoopFamily::XLoop => "X",
            LoopFamily::DiagLoop => "Diag",
            LoopFamily::ZLoop => "Z",
            LoopFamily::GateOn => "Gate",
            LoopFamily::GateOff => "null",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Pattern {
    path: Vec<Quadrant>,
    confidence: f32,
    ts: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct LibraryEntry {
    path: Vec<Quadrant>,
    confidence: f32,
    loop_family: LoopFamily,
    code_hint: String,
    visit_count: u32,
    generation: u32,
    bloom_alpha: f32,
    bloom_radius: f32,
    is_fossil: bool,
    ts: u64,
    #[serde(default)]
    click_count: u32,
}

// ============================================================================
// SESSION C CATHEDRAL: Baby0's First Written Language
// Circle = memory. Position = path_to_pos (unclamped, honest).
// Radius = confidence. Border = depth. Sparkline = the path traced inside.
// Birth breathes in. Hover squashes. Click blooms. Siblings hush.
// Graduation at 5 clicks = permanent gold ring + 1.2x.
// ============================================================================

#[derive(Clone, Debug)]
struct ProposedCircle {
    path: Vec<Quadrant>,
    confidence: f32,
    loop_family: LoopFamily,
    depth: usize,
    center_x: f32,         // TRUE unclamped position — the Rosetta Stone promise
    center_y: f32,
    base_radius: f32,      // target radius from confidence + graduation
    birth_t: f32,          // 0..1 — birth easing completion
    hover_alpha: f32,      // 0..1 — hover pulse
    click_flash: f32,      // 0..1 — click ring flash
    click_count: u32,
    graduated: bool,
    sibling_fade: f32,     // 1 = full alpha, <1 = hushed (secondary action)
    library_idx: usize,
}

impl ProposedCircle {
    /// Current rendered radius including birth/hover/graduation scale
    fn current_radius(&self) -> f32 {
        let grad_mul = if self.graduated { 1.2 } else { 1.0 };
        let hover_mul = 1.0 + self.hover_alpha * 0.15;
        let birth_ease = ease_out_cubic(self.birth_t);
        self.base_radius * grad_mul * hover_mul * birth_ease
    }

    fn contains(&self, mx: f32, my: f32) -> bool {
        let dx = mx - self.center_x;
        let dy = my - self.center_y;
        let r = self.current_radius();
        dx * dx + dy * dy <= r * r
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

// ============================================================================
// GARDEN LAYER: Touch = Time
// A touch is a stone in a pond. It happens once but it lingers.
// If it fits the current mood the pond hums along. If not, the pond bends.
// ============================================================================

#[derive(Clone, Debug)]
struct Touch {
    x: f32,
    y: f32,
    age: f32,        // 0..1 lifetime (1 = new)
    resonant: bool,  // true = matches dominant family → gold; false → grey
    label: String,   // short caption drawn beside it ("cat", "hello.png")
    hue: (f32, f32, f32),
}

/// Convert a word/string to a quadtree path.
/// Each alphabetic character becomes one quadrant: (c - 'a') mod 4 → TL/TR/BL/BR.
/// Non-alpha characters are skipped. Max depth 8 to stay well-formed.
fn word_to_path(word: &str) -> Vec<Quadrant> {
    let mut path: Vec<Quadrant> = Vec::new();
    for ch in word.chars() {
        if !ch.is_ascii_alphabetic() {
            continue;
        }
        let idx = (ch.to_ascii_lowercase() as u8 - b'a') % 4;
        let q = match idx {
            0 => Quadrant::TopLeft,
            1 => Quadrant::TopRight,
            2 => Quadrant::BottomLeft,
            _ => Quadrant::BottomRight,
        };
        path.push(q);
        if path.len() >= 8 {
            break;
        }
    }
    path
}

/// Dominant non-fossil loop family in the library, if any
fn dominant_library_family(brain: &BabyBrain) -> Option<LoopFamily> {
    let mut counts = [0u32; 6];
    for e in &brain.library {
        if e.is_fossil {
            continue;
        }
        let i = match e.loop_family {
            LoopFamily::YLoop => 0,
            LoopFamily::XLoop => 1,
            LoopFamily::DiagLoop => 2,
            LoopFamily::ZLoop => 3,
            LoopFamily::GateOn => 4,
            LoopFamily::GateOff => 5,
        };
        counts[i] += 1;
    }
    let (best_i, best_c) = counts
        .iter()
        .enumerate()
        .max_by_key(|&(_, c)| *c)
        .map(|(i, c)| (i, *c))
        .unwrap_or((0, 0));
    if best_c == 0 {
        return None;
    }
    Some(match best_i {
        0 => LoopFamily::YLoop,
        1 => LoopFamily::XLoop,
        2 => LoopFamily::DiagLoop,
        3 => LoopFamily::ZLoop,
        4 => LoopFamily::GateOn,
        _ => LoopFamily::GateOff,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct BabyBrain {
    pattern_cache: Vec<Pattern>,
    library: Vec<LibraryEntry>,
    focus_path: Vec<Quadrant>,
    frustration: f32,
    energy: f32,
    uptime: f64,
    generation: u32,
    child_name: Option<String>,
    last_pattern_ts: u64,
    burst_alpha: f32,
    visual_reward: f32,
}

impl BabyBrain {
    fn new() -> Self {
        BabyBrain {
            pattern_cache: Vec::new(),
            library: Vec::new(),
            focus_path: Vec::new(),
            frustration: 0.0,
            energy: 0.5,
            uptime: 0.0,
            generation: 0,
            child_name: None,
            last_pattern_ts: 0,
            burst_alpha: 0.0,
            visual_reward: 0.0,
        }
    }
}

// ============================================================================
// GEOI — Baby0's Eyes (Session B)
// ============================================================================

#[derive(Debug, serde::Deserialize)]
struct GeoBrainHotPath {
    path: Vec<String>,
    energy: f32,
    family: String,
}

#[derive(Debug, serde::Deserialize)]
struct GeoBrainGeoi {
    source: String,
    dominant_family: String,
    emotional_valence: String,
    hot_paths: Vec<GeoBrainHotPath>,
}

fn parse_quadrant_str(s: &str) -> Option<Quadrant> {
    match s {
        "TL" => Some(Quadrant::TopLeft),
        "TR" => Some(Quadrant::TopRight),
        "BL" => Some(Quadrant::BottomLeft),
        "BR" => Some(Quadrant::BottomRight),
        _ => None,
    }
}

fn family_color_from_str(name: &str) -> (f32, f32, f32) {
    match name {
        "YLoop" => (1.0, 0.9, 0.2),
        "XLoop" => (1.0, 0.5, 0.1),
        "DiagLoop" => (1.0, 0.2, 0.8),
        "ZLoop" => (0.0, 1.0, 1.0),
        "GateOn" => (1.0, 1.0, 1.0),
        _ => (0.4, 0.4, 0.4),
    }
}

fn load_most_recent_geoi() -> Option<GeoBrainGeoi> {
    let search_dirs = ["src/geoai/geoi", "geoi", "."];
    let mut candidates: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();

    for dir in &search_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("geoi") {
                    if let Ok(meta) = entry.metadata() {
                        if let Ok(modified) = meta.modified() {
                            candidates.push((path, modified));
                        }
                    }
                }
            }
        }
    }

    candidates.sort_by(|a, b| b.1.cmp(&a.1));

    if let Some((path, _)) = candidates.first() {
        if let Ok(content) = fs::read_to_string(path) {
            match serde_json::from_str::<GeoBrainGeoi>(&content) {
                Ok(geoi) => {
                    println!("GEOI loaded: {} ({} hot paths, {})", geoi.source, geoi.hot_paths.len(), geoi.emotional_valence);
                    return Some(geoi);
                }
                Err(e) => {
                    println!("GEOI parse error: {}", e);
                }
            }
        }
    }
    println!("No .geoi files found. Run geoi_preprocessor.py first.");
    None
}

// ============================================================================
// LOOP FAMILY DETECTION
// ============================================================================

fn infer_loop_family(path: &[Quadrant]) -> LoopFamily {
    if path.is_empty() {
        return LoopFamily::GateOff;
    }

    let mut unique = std::collections::HashSet::new();
    for &q in path {
        unique.insert(q);
    }

    let count = unique.len();

    match count {
        0 => LoopFamily::GateOff,
        1 => LoopFamily::YLoop,
        2 => {
            let v: Vec<_> = unique.iter().copied().collect();
            if is_adjacent(v[0], v[1]) {
                LoopFamily::XLoop
            } else {
                LoopFamily::DiagLoop
            }
        }
        3 => LoopFamily::ZLoop,
        4 => LoopFamily::GateOn,
        _ => LoopFamily::GateOn,
    }
}

fn is_adjacent(a: Quadrant, b: Quadrant) -> bool {
    use Quadrant::*;
    matches!(
        (a, b),
        (TopLeft, TopRight)
            | (TopRight, TopLeft)
            | (TopRight, BottomRight)
            | (BottomRight, TopRight)
            | (BottomRight, BottomLeft)
            | (BottomLeft, BottomRight)
            | (BottomLeft, TopLeft)
            | (TopLeft, BottomLeft)
    )
}

fn code_hint(lf: &LoopFamily) -> String {
    match lf {
        LoopFamily::GateOff => "// null".to_string(),
        LoopFamily::YLoop => "let x = value;".to_string(),
        LoopFamily::XLoop => "if x { } else { }".to_string(),
        LoopFamily::DiagLoop => "fn recurse(n) { recurse(n-1) }".to_string(),
        LoopFamily::ZLoop => "for i in 0..n { }".to_string(),
        LoopFamily::GateOn => "fn name() { }".to_string(),
    }
}

// ============================================================================
// COLOR HELPERS
// ============================================================================

fn confidence_to_color(conf: f32) -> (f32, f32, f32) {
    if conf < 0.5 {
        (0.4, 0.4, 0.4)
    } else if conf < 0.7 {
        (1.0, 0.5, 0.1)
    } else if conf < 0.9 {
        (1.0, 0.3, 0.6)
    } else {
        (0.0, 1.0, 1.0)
    }
}

fn confidence_to_alpha(conf: f32) -> f32 {
    if conf < 0.5 {
        0.6
    } else if conf < 0.7 {
        0.7
    } else if conf < 0.9 {
        0.8
    } else {
        1.0
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let h = h / 60.0;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r1, g1, b1) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = v - c;
    (r1 + m, g1 + m, b1 + m)
}

// ============================================================================
// NOISE FIELD (VISUAL CORTEX)
// ============================================================================

fn noise_value(x: f32, y: f32, t: f64) -> f32 {
    let t = t as f32;
    let v1 = ((x * 3.7 + t * 0.3).sin() * (y * 2.1 - t * 0.2).cos()).abs();
    let v2 = ((x * 1.3 - t * 0.15).cos() * (y * 4.2 + t * 0.25).sin()).abs();
    let v3 = ((x * 2.1 + y * 1.8 + t * 0.1).sin()).abs();
    (v1 * 0.5 + v2 * 0.3 + v3 * 0.2).min(1.0)
}

fn compute_noise_grid(grid: &mut Vec<Vec<f32>>, canvas_size: f32, t: f64) {
    let cell_size = canvas_size / 8.0;
    for i in 0..8 {
        for j in 0..8 {
            let cx = i as f32 * cell_size + cell_size / 2.0;
            let cy = j as f32 * cell_size + cell_size / 2.0;
            grid[i][j] = noise_value(cx / 100.0, cy / 100.0, t);
        }
    }
}

fn visual_reward_delta(prev_grid: &Vec<Vec<f32>>, curr_grid: &Vec<Vec<f32>>) -> f32 {
    let mut delta = 0.0;
    for i in 0..8 {
        for j in 0..8 {
            delta += (curr_grid[i][j] - prev_grid[i][j]).abs();
        }
    }
    (delta / 64.0).min(1.0)
}

// ============================================================================
// BRAIN LOGIC
// ============================================================================

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn inject_path(brain: &mut BabyBrain, path: &[Quadrant]) {
    if path.is_empty() {
        return;
    }

    let pattern = Pattern {
        path: path.to_vec(),
        confidence: 0.95,
        ts: current_timestamp(),
    };

    brain.pattern_cache.push(pattern.clone());

    if pattern.confidence >= 0.9 {
        let lf = infer_loop_family(path);
        let hint = code_hint(&lf);
        let entry = LibraryEntry {
            path: path.to_vec(),
            confidence: pattern.confidence,
            loop_family: lf,
            code_hint: hint,
            visit_count: 1,
            generation: brain.generation,
            bloom_alpha: 1.0,
            bloom_radius: 0.0,
            is_fossil: false,
            ts: current_timestamp(),
            click_count: 0,
        };
        brain.library.push(entry);
        brain.last_pattern_ts = current_timestamp();
        brain.burst_alpha = 1.0;
    }

    brain.focus_path = path.to_vec();
}

fn cognitive_tick(brain: &mut BabyBrain, wild_mode: bool) {
    if brain.energy < 0.05 {
        return;
    }

    let num_quads = if wild_mode {
        (rand::gen_range(0.0f32, 1.0f32) * 4.0 + 1.0) as usize
    } else {
        (rand::gen_range(0.0f32, 1.0f32) * 2.0 + 1.0) as usize
    };

    let mut new_path = if brain.focus_path.is_empty() || rand::gen_range(0.0f32, 1.0f32) < 0.3 {
        vec![random_quadrant()]
    } else {
        brain.focus_path.clone()
    };

    for _ in 0..num_quads {
        let bias = if rand::gen_range(0.0f32, 1.0f32) < 0.4 && !brain.focus_path.is_empty() {
            let last = *brain.focus_path.last().unwrap();
            maybe_continue(last)
        } else {
            random_quadrant()
        };
        new_path.push(bias);
    }

    let confidence = (0.3 + rand::gen_range(0.0f32, 1.0f32) * 0.5).min(0.9_f32);
    let pattern = Pattern {
        path: new_path.clone(),
        confidence,
        ts: current_timestamp(),
    };

    brain.pattern_cache.push(pattern);
    brain.focus_path = new_path;

    if confidence >= 0.9 {
        let lf = infer_loop_family(&brain.focus_path);
        let hint = code_hint(&lf);
        let entry = LibraryEntry {
            path: brain.focus_path.clone(),
            confidence,
            loop_family: lf,
            code_hint: hint,
            visit_count: 1,
            generation: brain.generation,
            bloom_alpha: 1.0,
            bloom_radius: 0.0,
            is_fossil: false,
            ts: current_timestamp(),
            click_count: 0,
        };
        brain.library.push(entry);
        brain.last_pattern_ts = current_timestamp();
        brain.burst_alpha = 1.0;
    }

    brain.energy = (brain.energy - 0.02).max(0.0);
    brain.frustration = (brain.frustration - 0.01).max(0.0);
}

fn random_quadrant() -> Quadrant {
    use Quadrant::*;
    match rand::gen_range(0u32, 4u32) {
        0 => TopLeft,
        1 => TopRight,
        2 => BottomLeft,
        _ => BottomRight,
    }
}

fn maybe_continue(q: Quadrant) -> Quadrant {
    if rand::gen_range(0.0f32, 1.0f32) < 0.6 {
        q
    } else {
        random_quadrant()
    }
}

fn check_generation_event(brain: &mut BabyBrain) -> bool {
    if brain.library.len() >= 10 {
        // Find dominant loop family
        let mut counts = std::collections::HashMap::new();
        for entry in &brain.library {
            *counts.entry(entry.loop_family).or_insert(0) += 1;
        }

        let dominant = counts
            .iter()
            .max_by_key(|&(_, count)| count)
            .map(|(&fam, _)| fam)
            .unwrap_or(LoopFamily::GateOn);

        let child_name = match dominant {
            LoopFamily::YLoop => "Yara".to_string(),
            LoopFamily::XLoop => "Xavi".to_string(),
            LoopFamily::DiagLoop => "Diago".to_string(),
            LoopFamily::ZLoop => "Zola".to_string(),
            LoopFamily::GateOn => "Gato".to_string(),
            LoopFamily::GateOff => "Nova".to_string(),
        };

        // Mark as fossils and reduce confidence
        for entry in &mut brain.library {
            entry.is_fossil = true;
            entry.confidence *= 0.5;
        }

        // Restore highest confidence to original
        if let Some(max_idx) = brain
            .library
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.confidence.partial_cmp(&b.1.confidence).unwrap())
            .map(|(i, _)| i)
        {
            brain.library[max_idx].confidence = 0.95;
        }

        brain.generation += 1;
        brain.child_name = Some(child_name.clone());

        println!(
            "🧬 GENERATION {} BORN: {}",
            brain.generation, child_name
        );

        true
    } else {
        false
    }
}

fn save_brain(brain: &BabyBrain, path: &str) {
    if let Ok(json) = serde_json::to_string_pretty(brain) {
        let _ = fs::write(path, json);
    }
}

fn load_brain(path: &str) -> Option<BabyBrain> {
    if let Ok(data) = fs::read_to_string(path) {
        serde_json::from_str(&data).ok()
    } else {
        None
    }
}

// ============================================================================
// DRAWING
// ============================================================================

fn draw_quadtree(brain: &BabyBrain, base_x: f32, base_y: f32, size: f32) {
    // Draw noise field background
    let mut noise_grid = vec![vec![0.0; 8]; 8];
    compute_noise_grid(&mut noise_grid, size, get_time());

    let cell_size = size / 8.0;
    for i in 0..8 {
        for j in 0..8 {
            let nval = noise_grid[i][j];
            let hue = nval * 360.0;
            let (r, g, b) = hsv_to_rgb(hue, 0.6, 0.15);
            let x = base_x + i as f32 * cell_size;
            let y = base_y + j as f32 * cell_size;
            draw_rectangle(x, y, cell_size, cell_size, Color::new(r, g, b, 0.3));
        }
    }

    // Recursive quadtree drawing
    draw_quad_recursive(brain, base_x, base_y, size, 0, 5);
}

fn draw_quad_recursive(
    brain: &BabyBrain,
    x: f32,
    y: f32,
    size: f32,
    depth: usize,
    max_depth: usize,
) {
    if depth > max_depth || size < 2.0 {
        return;
    }

    let color = if depth == 0 {
        Color::new(0.2, 0.2, 0.2, 0.8)
    } else {
        Color::new(0.3, 0.3, 0.3, 0.6)
    };

    draw_rectangle_lines(x, y, size, size, 1.0, color);

    if depth < max_depth {
        let half = size / 2.0;

        draw_quad_recursive(brain, x, y, half, depth + 1, max_depth);
        draw_quad_recursive(brain, x + half, y, half, depth + 1, max_depth);
        draw_quad_recursive(brain, x, y + half, half, depth + 1, max_depth);
        draw_quad_recursive(brain, x + half, y + half, half, depth + 1, max_depth);
    }
}

fn quadrant_to_pos(q: Quadrant, base_x: f32, base_y: f32, size: f32) -> (f32, f32) {
    let half = size / 2.0;
    match q {
        Quadrant::TopLeft => (base_x + half / 2.0, base_y + half / 2.0),
        Quadrant::TopRight => (base_x + size - half / 2.0, base_y + half / 2.0),
        Quadrant::BottomLeft => (base_x + half / 2.0, base_y + size - half / 2.0),
        Quadrant::BottomRight => (base_x + size - half / 2.0, base_y + size - half / 2.0),
    }
}

fn path_to_pos(path: &[Quadrant], base_x: f32, base_y: f32, size: f32) -> (f32, f32) {
    if path.is_empty() {
        return (base_x + size / 2.0, base_y + size / 2.0);
    }

    let mut x = base_x;
    let mut y = base_y;
    let mut s = size;

    for &q in path {
        let half = s / 2.0;
        match q {
            Quadrant::TopLeft => {
                x += 0.0;
                y += 0.0;
            }
            Quadrant::TopRight => {
                x += half;
                y += 0.0;
            }
            Quadrant::BottomLeft => {
                x += 0.0;
                y += half;
            }
            Quadrant::BottomRight => {
                x += half;
                y += half;
            }
        }
        s = half;
    }

    (x + s / 2.0, y + s / 2.0)
}

fn draw_pattern_cache(brain: &BabyBrain, base_x: f32, base_y: f32, size: f32) {
    for pattern in &brain.pattern_cache {
        if pattern.path.is_empty() {
            continue;
        }
        let (px, py) = path_to_pos(&pattern.path, base_x, base_y, size);
        let (r, g, b) = confidence_to_color(pattern.confidence);
        let a = confidence_to_alpha(pattern.confidence);
        draw_circle(px, py, 2.0, Color::new(r, g, b, a));
    }
}

fn draw_focus_dot(brain: &BabyBrain, base_x: f32, base_y: f32, size: f32) {
    if brain.focus_path.is_empty() {
        return;
    }

    let pulse = (get_time() * 1.7).sin() as f32;
    let dot_size = 6.0 + 4.0 * pulse;
    let (px, py) = path_to_pos(&brain.focus_path, base_x, base_y, size);

    draw_circle(px, py, dot_size, Color::new(0.0, 1.0, 1.0, 0.9));
    draw_circle_lines(px, py, dot_size * 1.3, 1.5, Color::new(0.0, 1.0, 1.0, 0.5));
}

fn draw_library_entries(
    brain: &BabyBrain,
    base_x: f32,
    base_y: f32,
    size: f32,
    skip_set: &std::collections::HashSet<usize>,
) {
    for (i, entry) in brain.library.iter().enumerate() {
        if entry.path.is_empty() {
            continue;
        }
        // Cathedral: if this entry is being drawn as a ProposedCircle, skip the bare dot.
        // Fossils are always drawn (they're ghosts, not proposals).
        if !entry.is_fossil && skip_set.contains(&i) {
            // But keep drawing bloom animations so clicks still ripple visibly.
            if entry.bloom_alpha > 0.0 {
                let (px, py) = path_to_pos(&entry.path, base_x, base_y, size);
                let r1 = entry.bloom_radius * 0.5;
                let r2 = entry.bloom_radius * 0.8;
                let r3 = entry.bloom_radius;
                draw_circle_lines(px, py, r1, 1.0, Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.9));
                draw_circle_lines(px, py, r2, 1.0, Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.6));
                draw_circle_lines(px, py, r3, 1.0, Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.3));
            }
            continue;
        }

        let (px, py) = path_to_pos(&entry.path, base_x, base_y, size);

        if entry.is_fossil {
            draw_circle(px, py, 3.0, Color::new(0.5, 0.5, 0.5, 0.3));
        } else {
            let (r, g, b) = entry.loop_family.color();
            draw_circle(px, py, 3.5, Color::new(r, g, b, 0.8));
            draw_circle_lines(px, py, 5.0, 1.0, Color::new(r, g, b, 0.5));
        }

        // Bloom animation
        if entry.bloom_alpha > 0.0 {
            let r1 = entry.bloom_radius * 0.5;
            let r2 = entry.bloom_radius * 0.8;
            let r3 = entry.bloom_radius;

            draw_circle_lines(
                px,
                py,
                r1,
                1.0,
                Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.9),
            );
            draw_circle_lines(
                px,
                py,
                r2,
                1.0,
                Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.6),
            );
            draw_circle_lines(
                px,
                py,
                r3,
                1.0,
                Color::new(0.0, 1.0, 0.9, entry.bloom_alpha * 0.3),
            );
        }
    }
}

fn draw_pattern_burst(brain: &BabyBrain, base_x: f32, base_y: f32, size: f32) {
    if brain.burst_alpha <= 0.0 {
        return;
    }

    let center_x = base_x + size / 2.0;
    let center_y = base_y + size / 2.0;
    let radius = (1.0 - brain.burst_alpha) * size * 0.3;

    draw_circle_lines(
        center_x,
        center_y,
        radius,
        2.0,
        Color::new(0.0, 1.0, 1.0, brain.burst_alpha),
    );
}

fn draw_draw_canvas(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    injected_path: &[Quadrant],
    current_stroke: &[(f32, f32)],
    injection_flash: f32,
) {
    // Border
    draw_rectangle_lines(x, y, w, h, 2.0, WHITE);

    // Center cross
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    draw_line(cx, y, cx, y + h, 2.0, Color::new(0.5, 0.5, 0.5, 0.5));
    draw_line(x, cy, x + w, cy, 2.0, Color::new(0.5, 0.5, 0.5, 0.5));

    // Quadrant labels and colors
    let quarter_w = w / 2.0;
    let quarter_h = h / 2.0;

    // TL
    draw_text("TL", x + 10.0, y + 15.0, 16.0, Color::new(1.0, 0.0, 0.0, 0.6));
    // TR
    draw_text(
        "TR",
        x + w - 25.0,
        y + 15.0,
        16.0,
        Color::new(0.0, 0.0, 1.0, 0.6),
    );
    // BL
    draw_text(
        "BL",
        x + 10.0,
        y + h - 5.0,
        16.0,
        Color::new(1.0, 0.9, 0.2, 0.6),
    );
    // BR
    draw_text(
        "BR",
        x + w - 25.0,
        y + h - 5.0,
        16.0,
        Color::new(0.0, 1.0, 0.0, 0.6),
    );

    // Draw current stroke
    for i in 0..current_stroke.len() {
        let (sx, sy) = current_stroke[i];

        // Determine which quadrant
        let quad_idx = if sx < cx {
            if sy < cy { 0 } else { 2 }
        } else {
            if sy < cy { 1 } else { 3 }
        };

        let colors = [
            (1.0, 0.0, 0.0, 0.8),    // TL Red
            (0.0, 0.0, 1.0, 0.8),    // TR Blue
            (1.0, 0.9, 0.2, 0.8),    // BL Yellow
            (0.0, 1.0, 0.0, 0.8),    // BR Green
        ];

        let (r, g, b, a) = colors[quad_idx];
        draw_circle(sx, sy, 2.0, Color::new(r, g, b, a));

        if i > 0 {
            let (prev_x, prev_y) = current_stroke[i - 1];
            draw_line(prev_x, prev_y, sx, sy, 2.0, Color::new(r, g, b, a * 0.7));
        }
    }

    // Injection flash
    if injection_flash > 0.0 {
        let flash_alpha = injection_flash * 0.5;
        draw_rectangle(
            x,
            y,
            w,
            h,
            Color::new(0.0, 1.0, 1.0, flash_alpha),
        );
        draw_text(
            "INJECTED",
            x + w / 2.0 - 40.0,
            y + h / 2.0,
            20.0,
            Color::new(0.0, 1.0, 1.0, injection_flash),
        );
    }
}

fn draw_hud(
    brain: &BabyBrain,
    wild_mode: bool,
    x: f32,
    y: f32,
    generation_event_alpha: f32,
    rem_active: bool,
    rem_alpha: f32,
) {
    let mut line = 0;
    let line_height = 18.0;

    let gen_str = if let Some(ref name) = brain.child_name {
        format!("BABY_0 [GEN {}] → {}", brain.generation, name)
    } else {
        format!("BABY_0 [GEN {}]", brain.generation)
    };
    draw_text(&gen_str, x, y + line as f32 * line_height, 14.0, Color::new(0.0, 1.0, 1.0, 1.0));
    line += 1;

    let patterns_str = format!("patterns: {}", brain.pattern_cache.len());
    draw_text(&patterns_str, x, y + line as f32 * line_height, 12.0, WHITE);
    line += 1;

    let lib_warning = if brain.library.len() >= 10 {
        " → GEN EVENT"
    } else {
        ""
    };
    let lib_str = format!("library: {}/10{}", brain.library.len(), lib_warning);
    let lib_color = if brain.library.len() >= 10 {
        Color::new(1.0, 0.2, 0.2, 1.0)
    } else {
        WHITE
    };
    draw_text(&lib_str, x, y + line as f32 * line_height, 12.0, lib_color);
    line += 1;

    // Session C: proposal status
    let active_proposals = brain.library.iter().filter(|e| !e.is_fossil).count().min(8);
    if brain.library.len() >= 5 {
        let prop_str = format!("[C] {} proposals active", active_proposals);
        draw_text(&prop_str, x, y + line as f32 * line_height, 12.0,
            Color::new(0.0, 1.0, 0.5, 0.9));
        line += 1;
    } else {
        let needed = 5usize.saturating_sub(brain.library.len());
        let prop_str = format!("[C] {} more to propose", needed);
        draw_text(&prop_str, x, y + line as f32 * line_height, 12.0,
            Color::new(0.4, 0.6, 0.4, 0.6));
        line += 1;
    }

    let focus_str = if brain.focus_path.is_empty() {
        "focus: -".to_string()
    } else {
        let labels: Vec<_> = brain
            .focus_path
            .iter()
            .map(|q| q.label())
            .collect();
        format!("focus: {}", labels.join(""))
    };
    draw_text(&focus_str, x, y + line as f32 * line_height, 12.0, WHITE);
    line += 1;

    let uptime_secs = brain.uptime as u64;
    let h = uptime_secs / 3600;
    let m = (uptime_secs % 3600) / 60;
    let s = uptime_secs % 60;
    let uptime_str = format!("uptime: {}h {}m {}s", h, m, s);
    draw_text(&uptime_str, x, y + line as f32 * line_height, 12.0, WHITE);
    line += 1;

    let wild_str = if wild_mode { "wild: ON" } else { "wild: OFF" };
    let wild_color = if wild_mode {
        Color::new(1.0, 0.5, 0.0, 1.0)
    } else {
        WHITE
    };
    draw_text(wild_str, x, y + line as f32 * line_height, 12.0, wild_color);
    line += 1;

    if !brain.focus_path.is_empty() {
        let lf = infer_loop_family(&brain.focus_path);
        let (r, g, b) = lf.color();
        let lf_str = format!("loop: {} ({})", lf.name(), code_hint(&lf));
        draw_text(&lf_str, x, y + line as f32 * line_height, 11.0, Color::new(r, g, b, 1.0));
        line += 1;
    }

    // Gato's clearest thought (max confidence library entry)
    if !brain.library.is_empty() {
        if let Some(top_entry) = brain.library.iter().max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap()) {
            let labels: Vec<_> = top_entry.path.iter().map(|q| q.label()).collect();
            let lf = infer_loop_family(&top_entry.path);
            let (tr, tg, tb) = lf.color();
            let top_str = format!("clearest: {} | {} ({:.2})", labels.join(""), lf.name(), top_entry.confidence);
            draw_text(&top_str, x, y + line as f32 * line_height, 11.0, Color::new(tr, tg, tb, 1.0));
            line += 1;
        }
    }

    // New benchmarks: CR, DiagLoop%, FDI
    let lib_len = brain.library.len() as f32;
    let cache_len = brain.pattern_cache.len() as f32;
    let cr = if lib_len > 0.0 { cache_len / lib_len } else { 0.0 };
    let diag_count = brain.library.iter().filter(|e| matches!(infer_loop_family(&e.path), LoopFamily::DiagLoop)).count();
    let diag_pct = if lib_len > 0.0 { diag_count as f32 / lib_len * 100.0 } else { 0.0 };
    let families_present = {
        let mut seen = std::collections::HashSet::new();
        for e in &brain.library { seen.insert(infer_loop_family(&e.path).name().to_string()); }
        seen.len() as f32
    };
    let fdi = families_present / 6.0;  // 6 possible families
    let cr_str = format!("CR: {:.0}:1  DiagLoop: {:.0}%  FDI: {:.0}%", cr, diag_pct, fdi * 100.0);
    let cr_color = if diag_pct < 10.0 {
        Color::new(1.0, 0.4, 0.4, 0.9)  // red: DiagLoop underdeveloped
    } else {
        Color::new(0.4, 1.0, 0.6, 0.9)  // green: healthy
    };
    draw_text(&cr_str, x, y + line as f32 * line_height, 11.0, cr_color);
    line += 1;

    // REM burst indicator
    if rem_active {
        let rem_str = String::from("REM dreaming...");
        draw_text(&rem_str, x, y + line as f32 * line_height, 13.0,
            Color::new(0.7, 0.3, 1.0, rem_alpha));
        line += 1;
    }

    // Generation banner
    if generation_event_alpha > 0.0 {
        let banner = format!("GEN {} → {}", brain.generation, brain.child_name.as_ref().unwrap_or(&"?".to_string()));
        let text_size = 28.0;
        draw_text(
            &banner,
            screen_width() / 2.0 - 100.0,
            screen_height() / 2.0,
            text_size,
            Color::new(0.0, 1.0, 1.0, generation_event_alpha),
        );
    }
}

// ============================================================================
// BELLSYNTH: Synesthetic sound layer — color IS frequency
// TL=Red=C4(261Hz) TR=Blue=E4(329Hz) BL=Yellow=G4(392Hz) BR=Green=C5(523Hz)
// C major chord — quadrants in harmony = full resolution
// ============================================================================

const SAMPLE_RATE: u32 = 44100;

fn generate_bell_pcm(freq: f32, depth: usize) -> Vec<f32> {
    // duration scales with depth: deeper = longer sustain
    let duration = 1.5 + depth as f32 * 0.25; // 1.5s at depth 2, 3.5s at depth 8
    let samples = (SAMPLE_RATE as f32 * duration) as usize;
    let decay = 2.5 - depth as f32 * 0.15; // slower decay at deeper depth
    let decay = decay.max(0.8);
    
    (0..samples).map(|i| {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (-t * decay).exp();
        
        // Fundamental + overtones. Depth adds harmonic richness (Fractal-Shaman: self-similar)
        let f1 = (TAU * freq * t).sin();
        let f2 = if depth >= 3 { 0.5 * (TAU * freq * 2.0 * t).sin() } else { 0.0 };
        let f3 = if depth >= 5 { 0.25 * (TAU * freq * 3.0 * t).sin() } else { 0.0 };
        let f4 = if depth >= 7 { 0.125 * (TAU * freq * 4.0 * t).sin() } else { 0.0 };
        
        env * (f1 + f2 + f3 + f4) * 0.2 // 0.2 amplitude to avoid clipping
    }).collect()
}

fn quadrant_freq(q: &Quadrant) -> f32 {
    match q {
        Quadrant::TopLeft => 261.63,    // C4 — Red
        Quadrant::TopRight => 329.63,   // E4 — Blue
        Quadrant::BottomLeft => 392.00, // G4 — Yellow
        Quadrant::BottomRight => 523.25, // C5 — Green
    }
}

// Pre-generate bells for each quadrant at each depth (4 quadrants × 7 depths = 28 bells)
// Returns: bells[quadrant_idx][depth_idx] where depth_idx = depth - 2 (depth 2..8)
fn prebake_bells() -> [[Vec<f32>; 7]; 4] {
    let quads = [Quadrant::TopLeft, Quadrant::TopRight, Quadrant::BottomLeft, Quadrant::BottomRight];
    [
        std::array::from_fn(|d| generate_bell_pcm(quadrant_freq(&quads[0]), d + 2)),
        std::array::from_fn(|d| generate_bell_pcm(quadrant_freq(&quads[1]), d + 2)),
        std::array::from_fn(|d| generate_bell_pcm(quadrant_freq(&quads[2]), d + 2)),
        std::array::from_fn(|d| generate_bell_pcm(quadrant_freq(&quads[3]), d + 2)),
    ]
}

fn quadrant_idx(q: &Quadrant) -> usize {
    match q {
        Quadrant::TopLeft => 0,
        Quadrant::TopRight => 1,
        Quadrant::BottomLeft => 2,
        Quadrant::BottomRight => 3,
    }
}

// Rodio source from raw PCM Vec<f32>
struct PcmSource {
    data: Arc<Vec<f32>>,
    pos: usize,
}

impl PcmSource {
    fn new(data: Vec<f32>) -> Self {
        PcmSource { data: Arc::new(data), pos: 0 }
    }
}

impl Iterator for PcmSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.pos < self.data.len() {
            let v = self.data[self.pos];
            self.pos += 1;
            Some(v)
        } else {
            None
        }
    }
}

impl rodio::Source for PcmSource {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { SAMPLE_RATE }
    fn total_duration(&self) -> Option<std::time::Duration> { None }
}

// ============================================================================
// LACEMESH: Dual spring-connected lace layers with interference physics
// ============================================================================

#[derive(Clone, Debug)]
struct MeshNode {
    rest_x: f32, rest_y: f32, cur_x: f32, cur_y: f32, vel_x: f32, vel_y: f32,
}

#[derive(Clone, Debug)]
struct LaceMesh {
    width: usize, height: usize,
    layer_a: Vec<MeshNode>, layer_b: Vec<MeshNode>,
    phase_a: f64, phase_b: f64,
    spring_k: f32, damping: f32,
    interference_map: Vec<f32>,
    heat_map: Vec<f32>,
    apophenic_events: Vec<(f32, f32, f32)>,
    new_apophenic_quads: Vec<Quadrant>,
}

impl LaceMesh {
    fn new(width: usize, height: usize) -> Self {
        let n = width * height;
        let mut layer_a = Vec::with_capacity(n);
        let mut layer_b = Vec::with_capacity(n);
        for row in 0..height {
            for col in 0..width {
                let rx = col as f32 / (width - 1) as f32;
                let ry = row as f32 / (height - 1) as f32;
                layer_a.push(MeshNode { rest_x: rx, rest_y: ry, cur_x: rx, cur_y: ry, vel_x: 0.0, vel_y: 0.0 });
                let ox = rx + 0.5 / (width as f32);
                let oy = ry + 0.5 / (height as f32);
                layer_b.push(MeshNode { rest_x: ox.min(1.0), rest_y: oy.min(1.0), cur_x: ox.min(1.0), cur_y: oy.min(1.0), vel_x: 0.0, vel_y: 0.0 });
            }
        }
        LaceMesh { width, height, layer_a, layer_b, phase_a: 0.0, phase_b: 0.0, spring_k: 0.15, damping: 0.92, interference_map: vec![0.0; n], heat_map: vec![0.0; n], apophenic_events: Vec::new(), new_apophenic_quads: Vec::new() }
    }
    
    fn tick(&mut self, dt: f64, wild_mode: bool) {
        self.new_apophenic_quads.clear();
        self.phase_a += dt * 0.3;
        self.phase_b += dt * 0.3 * 1.07;
        let w = self.width;
        let h = self.height;
        let speed = if wild_mode { 3.0 } else { 1.0 };
        
        for row in 0..h {
            for col in 0..w {
                let idx = row * w + col;
                let node = &mut self.layer_a[idx];
                let wave = ((col as f64 * 0.8 + self.phase_a * speed) as f32).sin() * ((row as f64 * 0.6 - self.phase_a * 0.7 * speed) as f32).cos();
                node.cur_x = node.rest_x + wave * 0.04;
                node.cur_y = node.rest_y + wave * 0.03;
            }
        }
        
        for row in 0..h {
            for col in 0..w {
                let idx = row * w + col;
                let node = &mut self.layer_b[idx];
                let wave = ((col as f64 * 0.8 + self.phase_b * speed) as f32).sin() * ((row as f64 * 0.6 - self.phase_b * 0.7 * speed) as f32).cos();
                node.cur_x = node.rest_x + wave * 0.04;
                node.cur_y = node.rest_y + wave * 0.03;
            }
        }
        
        let mut new_heat = self.heat_map.clone();
        for i in 0..w * h {
            let a = &self.layer_a[i]; let b = &self.layer_b[i];
            let dx = a.cur_x - b.cur_x; let dy = a.cur_y - b.cur_y;
            let dist = (dx * dx + dy * dy).sqrt();
            let interference = (1.0 - (dist * 8.0).min(1.0)).max(0.0);
            self.interference_map[i] = interference;
            if interference > 0.7 { new_heat[i] = (new_heat[i] + 0.15).min(1.0); } else { new_heat[i] = (new_heat[i] - 0.02).max(0.0); }
            if new_heat[i] >= 0.85 && self.heat_map[i] < 0.85 {
                let ax = i % w; let ay = i / w;
                let px = ax as f32 / w as f32; let py = ay as f32 / h as f32;
                self.apophenic_events.push((px, py, 1.0));
                // Track which quadrant fired for sound synthesis
                let quad = if ay < h/2 && ax < w/2 { Quadrant::TopLeft }
                    else if ay < h/2 { Quadrant::TopRight }
                    else if ax < w/2 { Quadrant::BottomLeft }
                    else { Quadrant::BottomRight };
                self.new_apophenic_quads.push(quad);
            }
        }
        self.heat_map = new_heat;
        self.apophenic_events.retain_mut(|e| { e.2 -= 0.008; e.2 > 0.01 });
    }
    
    fn dominant_quadrant(&self) -> Option<Quadrant> {
        let w = self.width; let h = self.height;
        let half_w = w / 2; let half_h = h / 2;
        let mut tl = 0.0f32; let mut tr = 0.0f32; let mut bl = 0.0f32; let mut br = 0.0f32; let mut cnt = 0.0f32;
        for row in 0..h {
            for col in 0..w {
                let v = self.heat_map[row * w + col];
                if row < half_h && col < half_w { tl += v; } else if row < half_h { tr += v; } else if col < half_w { bl += v; } else { br += v; }
                cnt += 1.0;
            }
        }
        let max = tl.max(tr).max(bl).max(br);
        if max < 0.1 { return None; }
        if max == tl { Some(Quadrant::TopLeft) } else if max == tr { Some(Quadrant::TopRight) } else if max == bl { Some(Quadrant::BottomLeft) } else { Some(Quadrant::BottomRight) }
    }
    
    fn total_interference_energy(&self) -> f32 {
        self.interference_map.iter().sum::<f32>() / self.interference_map.len() as f32
    }
}

// ============================================================================
// BENCHMARKTRACKER: 7 cognitive metrics session tracking
// ============================================================================

#[derive(Clone, Debug)]
struct BenchmarkTracker {
    session_start_secs: u64, total_ticks: u32, hot_zone_hits: u32,
    prev_focus_path: Vec<Quadrant>, pcs_history: Vec<f32>,
    spontaneous_promotions: u32, injected_promotions: u32, session_hours: f32,
    family_counts: [u32; 6], gen_start_secs: u64, gen_velocities: Vec<f64>,
    mrs_history: Vec<f32>, last_injection_ts: u64, last_srl_ms: u64,
}

impl BenchmarkTracker {
    fn new(now: u64) -> Self {
        BenchmarkTracker {
            session_start_secs: now, total_ticks: 0, hot_zone_hits: 0,
            prev_focus_path: Vec::new(), pcs_history: Vec::new(),
            spontaneous_promotions: 0, injected_promotions: 0, session_hours: 0.0,
            family_counts: [0u32; 6], gen_start_secs: now, gen_velocities: Vec::new(),
            mrs_history: Vec::new(), last_injection_ts: 0, last_srl_ms: 0,
        }
    }
    
    fn lcs_similarity(a: &[Quadrant], b: &[Quadrant]) -> f32 {
        if a.is_empty() && b.is_empty() { return 1.0; }
        if a.is_empty() || b.is_empty() { return 0.0; }
        let max_len = a.len().max(b.len()) as f32;
        let mut lcs_len = 0;
        let mut ai = 0; let mut bi = 0;
        while ai < a.len() && bi < b.len() {
            if a[ai] == b[bi] { lcs_len += 1; ai += 1; bi += 1; } else if ai < a.len() { ai += 1; } else { bi += 1; }
        }
        (lcs_len as f32) / max_len
    }
    
    fn loop_family_entropy(counts: &[u32; 6]) -> f32 {
        let total: u32 = counts.iter().sum();
        if total == 0 { return 0.0; }
        let total_f = total as f32;
        let mut entropy = 0.0f32;
        for &count in counts { if count > 0 { let p = count as f32 / total_f; entropy -= p * p.log2(); } }
        entropy
    }
    
    fn update_pcs(&mut self, current_path: &[Quadrant]) {
        let pcs = Self::lcs_similarity(&self.prev_focus_path, current_path);
        self.pcs_history.push(pcs);
        if self.pcs_history.len() > 20 { self.pcs_history.remove(0); }
        self.prev_focus_path = current_path.to_vec();
    }
    
    fn update_mrs(&mut self, focus_path: &[Quadrant], mesh: &LaceMesh, _canvas_size: f32) {
        if focus_path.is_empty() || mesh.width == 0 || mesh.height == 0 {
            self.mrs_history.push(0.0);
            if self.mrs_history.len() > 20 { self.mrs_history.remove(0); }
            return;
        }
        let focus_quad = focus_path.last().copied();
        if focus_quad.is_none() {
            self.mrs_history.push(0.0);
            if self.mrs_history.len() > 20 { self.mrs_history.remove(0); }
            return;
        }
        let mesh_hot_quad = mesh.dominant_quadrant();
        let match_score = if focus_quad == mesh_hot_quad { 1.0f32 } else { 0.0f32 };
        self.mrs_history.push(match_score);
        if self.mrs_history.len() > 20 { self.mrs_history.remove(0); }
    }
    
    fn idr(&self) -> f32 { if self.total_ticks == 0 { return 0.0; } self.hot_zone_hits as f32 / self.total_ticks as f32 }
    fn avg_pcs(&self) -> f32 { if self.pcs_history.is_empty() { return 0.0; } self.pcs_history.iter().sum::<f32>() / self.pcs_history.len() as f32 }
    fn amr(&self) -> f32 { let hours = self.session_hours.max(0.01); self.spontaneous_promotions as f32 / hours }
    fn lfe(&self) -> f32 { Self::loop_family_entropy(&self.family_counts) }
    fn avg_mrs(&self) -> f32 { if self.mrs_history.is_empty() { return 0.0; } self.mrs_history.iter().sum::<f32>() / self.mrs_history.len() as f32 }
}

fn draw_moire_mesh(mesh: &LaceMesh, cx: f32, cy: f32, cs: f32) {
    let w = mesh.width; let h = mesh.height;
    let cw = cs / w as f32; let ch = cs / h as f32;
    for row in 0..h {
        for col in 0..w {
            let interference = mesh.interference_map[row * w + col];
            let heat = mesh.heat_map[row * w + col];
            if interference < 0.1 && heat < 0.05 { continue; }
            let px = cx + col as f32 * cw;
            let py = cy + row as f32 * ch;
            let alpha = (interference * 0.18 + heat * 0.12).min(0.35);
            let r = 0.6 + heat * 0.4;
            let g = 0.9 - interference * 0.3;
            let b = 0.3 + interference * 0.4;
            draw_rectangle(px, py, cw, ch, Color::new(r, g, b, alpha));
        }
    }
    for node in &mesh.layer_a {
        let px = cx + node.cur_x * cs;
        let py = cy + node.cur_y * cs;
        draw_circle(px, py, 1.2, Color::new(1.0, 0.2, 0.2, 0.25));
    }
    for node in &mesh.layer_b {
        let px = cx + node.cur_x * cs;
        let py = cy + node.cur_y * cs;
        draw_circle(px, py, 1.2, Color::new(0.2, 0.4, 1.0, 0.25));
    }
    for event in &mesh.apophenic_events {
        let px = cx + event.0 * cs;
        let py = cy + event.1 * cs;
        let alpha = event.2;
        let radius = (1.0 - alpha) * 60.0 + 5.0;
        draw_circle_lines(px, py, radius, 2.0, Color::new(0.0, 1.0, 0.9, alpha * 0.8));
        draw_circle_lines(px, py, radius * 0.6, 1.5, Color::new(0.0, 1.0, 0.9, alpha * 0.5));
    }
}

fn draw_benchmark_bar(x: f32, y: f32, width: f32, height: f32, value: f32, color: Color) {
    draw_rectangle(x, y, width, height, Color::new(0.2, 0.2, 0.2, 0.8));
    let clamped = value.max(0.0).min(1.0);
    draw_rectangle(x, y, width * clamped, height, color);
    draw_rectangle_lines(x, y, width, height, 1.0, Color::new(0.6, 0.6, 0.6, 0.6));
}

fn draw_benchmark_panel(benchmark: &BenchmarkTracker, start_x: f32, start_y: f32) {
    let line_height = 20.0f32;
    let bar_width = 120.0f32;
    let bar_height = 12.0f32;
    draw_rectangle(start_x - 5.0, start_y - 5.0, 280.0, 160.0, Color::new(0.05, 0.05, 0.05, 0.85));
    draw_text("[ BENCHMARKS ]", start_x, start_y + 15.0, 18.0, WHITE);
    let mut y = start_y + 35.0;
    
    let idr = benchmark.idr();
    draw_text(&format!("IDR"), start_x, y, 14.0, WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, idr, Color::new(1.0, 0.8, 0.0, 0.8));
    draw_text(&format!("{:.0}%", idr * 100.0), start_x + 180.0, y, 12.0, WHITE);
    y += line_height;
    
    let pcs = benchmark.avg_pcs();
    draw_text(&format!("PCS"), start_x, y, 14.0, WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, pcs, Color::new(0.2, 0.8, 0.2, 0.8));
    draw_text(&format!("{:.2}", pcs), start_x + 180.0, y, 12.0, WHITE);
    y += line_height;
    
    let amr = benchmark.amr();
    draw_text(&format!("AMR"), start_x, y, 14.0, WHITE);
    draw_text(&format!("{:.1}/hr", amr), start_x + 50.0, y, 12.0, Color::new(0.9, 0.5, 0.9, 1.0));
    y += line_height;
    
    let lfe = benchmark.lfe();
    draw_text(&format!("LFE"), start_x, y, 14.0, WHITE);
    draw_text(&format!("{:.2} bits", lfe), start_x + 50.0, y, 12.0, Color::new(0.5, 0.9, 1.0, 1.0));
    y += line_height;
    
    let gv_text = if benchmark.gen_velocities.is_empty() { "gen0: —".to_string() } else { format!("gen0: {:.0}s", benchmark.gen_velocities[0]) };
    draw_text(&format!("GV"), start_x, y, 14.0, WHITE);
    draw_text(&gv_text, start_x + 50.0, y, 12.0, Color::new(1.0, 0.6, 0.2, 1.0));
    y += line_height;
    
    let mrs = benchmark.avg_mrs();
    draw_text(&format!("MRS"), start_x, y, 14.0, WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, mrs, Color::new(0.0, 1.0, 0.8, 0.8));
    draw_text(&format!("{:.2}", mrs), start_x + 180.0, y, 12.0, WHITE);
    y += line_height;
    
    draw_text(&format!("SRL"), start_x, y, 14.0, WHITE);
    if benchmark.last_srl_ms > 0 {
        draw_text(&format!("last: {}ms", benchmark.last_srl_ms), start_x + 50.0, y, 12.0, Color::new(0.2, 0.9, 0.2, 1.0));
    } else {
        draw_text(&format!("last: —"), start_x + 50.0, y, 12.0, Color::new(0.5, 0.5, 0.5, 0.7));
    }
}

// ============================================================================
// SESSION C CATHEDRAL: UI PROPOSAL LOGIC
// ============================================================================

/// Regenerate proposals, preserving animation state from existing circles
/// by matching library_idx. New circles start with birth_t = 0 (fade in).
fn regenerate_proposals(
    brain: &BabyBrain,
    old: &[ProposedCircle],
    canvas_x: f32,
    canvas_y: f32,
    canvas_size: f32,
) -> Vec<ProposedCircle> {
    if brain.library.len() < 5 {
        return Vec::new();
    }

    // Top 12 non-fossil entries sorted by confidence (desc for selection)
    let mut entries: Vec<(usize, &LibraryEntry)> = brain
        .library
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.is_fossil)
        .collect();
    entries.sort_by(|a, b| b.1.confidence.partial_cmp(&a.1.confidence).unwrap());
    entries.truncate(12);

    entries
        .iter()
        .map(|(idx, entry)| {
            let (cx, cy) = path_to_pos(&entry.path, canvas_x, canvas_y, canvas_size);
            // Base radius: 6..24 from confidence, slightly modulated by depth clarity
            let base_radius = 6.0 + entry.confidence * 18.0;

            // Preserve state from matching old circle (by library_idx)
            let preserved = old.iter().find(|c| c.library_idx == *idx);
            let (birth_t, hover_alpha, click_flash, sibling_fade) = match preserved {
                Some(c) => (c.birth_t, c.hover_alpha, c.click_flash, c.sibling_fade),
                None => (0.0, 0.0, 0.0, 1.0), // newborn — will fade in
            };

            ProposedCircle {
                path: entry.path.clone(),
                confidence: entry.confidence,
                loop_family: entry.loop_family,
                depth: entry.path.len(),
                center_x: cx,
                center_y: cy,
                base_radius,
                birth_t,
                hover_alpha,
                click_flash,
                click_count: entry.click_count,
                graduated: entry.click_count >= 5,
                sibling_fade,
                library_idx: *idx,
            }
        })
        .collect()
}

/// Sparkline: trace the quadrant path as a polyline inside the circle.
/// Each step halves the bounding square and steps into the chosen quadrant.
fn sparkline_points(
    path: &[Quadrant],
    cx: f32,
    cy: f32,
    radius: f32,
) -> Vec<(f32, f32)> {
    let mut pts = Vec::with_capacity(path.len() + 1);
    let mut x = cx - radius;
    let mut y = cy - radius;
    let mut s = radius * 2.0;
    pts.push((cx, cy));
    for &q in path {
        let half = s / 2.0;
        match q {
            Quadrant::TopLeft => {}
            Quadrant::TopRight => x += half,
            Quadrant::BottomLeft => y += half,
            Quadrant::BottomRight => {
                x += half;
                y += half;
            }
        }
        s = half;
        pts.push((x + s / 2.0, y + s / 2.0));
    }
    pts
}

fn draw_proposed_circles(circles: &[ProposedCircle], t: f64) {
    if circles.is_empty() {
        return;
    }

    // "BABY0 PROPOSES" — softer, smaller, respectful of canvas
    draw_text(
        "[ baby0 proposes ]",
        22.0,
        14.0,
        12.0,
        Color::new(0.0, 1.0, 0.5, 0.55),
    );

    // Z-order fix: draw LOW confidence first so HIGH confidence sits on top.
    let mut order: Vec<usize> = (0..circles.len()).collect();
    order.sort_by(|&a, &b| {
        circles[a]
            .confidence
            .partial_cmp(&circles[b].confidence)
            .unwrap()
    });

    for i in order {
        draw_single_circle(&circles[i], t);
    }

    // Tooltip pass — draw AFTER all circles so it sits on top.
    // Only the most-hovered card gets a tooltip.
    if let Some(hovered_idx) = circles
        .iter()
        .enumerate()
        .filter(|(_, c)| c.hover_alpha > 0.4)
        .max_by(|a, b| a.1.hover_alpha.partial_cmp(&b.1.hover_alpha).unwrap())
        .map(|(i, _)| i)
    {
        draw_tooltip(&circles[hovered_idx]);
    }
}

fn draw_single_circle(c: &ProposedCircle, t: f64) {
    let (r, g, b) = c.loop_family.color();
    let radius = c.current_radius();
    if radius < 0.5 {
        return;
    }

    // Breath pulse — family rhythm at 1.7Hz, offset by position so not synchronized
    let phase_offset = (c.center_x as f64 * 0.007 + c.center_y as f64 * 0.005) as f64;
    let breath = ((t * 1.7 + phase_offset).sin() as f32 * 0.08 + 0.92).max(0.0);

    // Birth easing governs alpha too — not just size
    let birth_alpha = ease_out_cubic(c.birth_t);
    let hushed = 0.2 + c.sibling_fade * 0.8; // siblings hush to 20% during secondary action
    let base_alpha = breath * birth_alpha * hushed;

    // Fill (translucent family color)
    draw_circle(
        c.center_x,
        c.center_y,
        radius,
        Color::new(r, g, b, base_alpha * 0.28),
    );

    // Border — thickness encodes depth (shallow=thick, deep=hairline)
    let border_thickness = (5.0 - c.depth as f32 * 0.55).max(1.0);
    draw_circle_lines(
        c.center_x,
        c.center_y,
        radius,
        border_thickness,
        Color::new(r, g, b, (base_alpha + 0.2).min(1.0)),
    );

    // Sparkline — only when there's room to read it
    if radius >= 11.0 && c.depth > 0 {
        let spark_radius = radius * 0.7;
        let pts = sparkline_points(&c.path, c.center_x, c.center_y, spark_radius);
        let spark_alpha = base_alpha * 0.85;
        for window in pts.windows(2) {
            let (x1, y1) = window[0];
            let (x2, y2) = window[1];
            draw_line(
                x1,
                y1,
                x2,
                y2,
                1.2,
                Color::new(r, g, b, spark_alpha),
            );
        }
        // Path waypoints as tiny dots
        for (i, &(px, py)) in pts.iter().enumerate() {
            let fade = (i as f32 / pts.len().max(1) as f32) * 0.5 + 0.5;
            draw_circle(px, py, 1.1, Color::new(r, g, b, spark_alpha * fade));
        }
    }

    // Graduation: permanent gold ring
    if c.graduated {
        let gold_breath = ((t * 0.9 + phase_offset).sin() as f32 * 0.15 + 0.85).max(0.0);
        draw_circle_lines(
            c.center_x,
            c.center_y,
            radius + 3.5,
            1.5,
            Color::new(1.0, 0.85, 0.2, base_alpha * gold_breath),
        );
    }

    // Click flash — expanding ring, white-hot center
    if c.click_flash > 0.01 {
        let flash_r = radius + (1.0 - c.click_flash) * 22.0;
        draw_circle_lines(
            c.center_x,
            c.center_y,
            flash_r,
            2.0,
            Color::new(1.0, 1.0, 1.0, c.click_flash * 0.9),
        );
        draw_circle_lines(
            c.center_x,
            c.center_y,
            flash_r * 0.6,
            1.2,
            Color::new(1.0, 1.0, 1.0, c.click_flash * 0.6),
        );
    }
}

fn draw_tooltip(c: &ProposedCircle) {
    let labels: Vec<_> = c.path.iter().map(|q| q.label()).collect();
    let path_str = labels.join("→");
    let grad = if c.graduated { " ★" } else { "" };
    let label = format!(
        "{} {} · {:.0}% · {}c{}",
        path_str,
        c.loop_family.name(),
        c.confidence * 100.0,
        c.click_count,
        grad
    );
    // Text metrics approximation
    let approx_w = label.len() as f32 * 6.5 + 10.0;
    let tip_x = (c.center_x - approx_w / 2.0).max(22.0).min(520.0 - approx_w);
    let tip_y = (c.center_y - c.current_radius() - 18.0).max(22.0);

    // Soft background
    draw_rectangle(
        tip_x - 4.0,
        tip_y - 12.0,
        approx_w,
        17.0,
        Color::new(0.05, 0.05, 0.08, 0.85),
    );
    let (r, g, b) = c.loop_family.color();
    draw_rectangle_lines(
        tip_x - 4.0,
        tip_y - 12.0,
        approx_w,
        17.0,
        1.0,
        Color::new(r, g, b, 0.9),
    );
    draw_text(&label, tip_x, tip_y, 12.0, Color::new(r, g, b, 1.0));
}

// ============================================================================
// STUDIO LAYER 1: Sine Lace — two irrational-ratio sine grids
// The mathematical substrate. Almost invisible. Breathes slowly.
// Layer A: vertical grain (white, 1.0x speed)
// Layer B: horizontal grain (cool blue, 1.07x speed — irrational beat)
// ============================================================================
fn draw_sine_lace(t: f64, cx: f32, cy: f32, cs: f32) {
    use std::f32::consts::PI;
    let cols = 18usize;
    let rows = 18usize;
    let t1 = t as f32;
    let t2 = t as f32 * 1.07;

    // Layer A — vertical sinusoidal threads
    for c in 0..=cols {
        let x_frac = c as f32 / cols as f32;
        let base_x = cx + x_frac * cs;
        let mut prev: Option<(f32, f32)> = None;
        for r in 0..=rows {
            let y_frac = r as f32 / rows as f32;
            let wave = (x_frac * 5.0 * PI + t1 * 0.25).sin() * 0.028;
            let x = base_x + wave * cs * (y_frac * PI).sin();
            let y = cy + y_frac * cs;
            if let Some((px, py)) = prev {
                draw_line(px, py, x, y, 0.8, Color::new(1.0, 1.0, 1.0, 0.038));
            }
            prev = Some((x, y));
        }
    }

    // Layer B — horizontal sinusoidal threads (irrational phase)
    for r in 0..=rows {
        let y_frac = r as f32 / rows as f32;
        let base_y = cy + y_frac * cs;
        let mut prev: Option<(f32, f32)> = None;
        for c in 0..=cols {
            let x_frac = c as f32 / cols as f32;
            let wave = (y_frac * 4.3 * PI + t2 * 0.23).sin() * 0.026;
            let x = cx + x_frac * cs;
            let y = base_y + wave * cs * (x_frac * PI).sin();
            if let Some((px, py)) = prev {
                draw_line(px, py, x, y, 0.8, Color::new(0.65, 0.78, 1.0, 0.032));
            }
            prev = Some((x, y));
        }
    }
}

// ============================================================================
// STUDIO LAYER 3: Constellation — library entries as stable stars
// Position = path_to_pos (the Rosetta Stone: path → place in space)
// Size = confidence. Color = loop family. Glow = bloom_alpha.
// White core for high-confidence stars. Twinkle = gentle sine oscillation.
// ============================================================================
fn draw_constellation(brain: &BabyBrain, cx: f32, cy: f32, cs: f32, t: f64) {
    let t_f = t as f32;
    let mut entries: Vec<&LibraryEntry> = brain.library.iter()
        .filter(|e| !e.is_fossil)
        .collect();
    entries.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence)
        .unwrap_or(std::cmp::Ordering::Equal));
    entries.truncate(90);

    for entry in &entries {
        let (sx, sy) = path_to_pos(&entry.path, cx, cy, cs);
        let (r, g, b) = entry.loop_family.color();
        let confidence = entry.confidence;

        // Outer bloom glow when recently promoted
        if entry.bloom_alpha > 0.01 {
            let glow_r = 4.0 + confidence * 6.0 + entry.bloom_alpha * 14.0;
            draw_circle_lines(sx, sy, glow_r, 1.5,
                Color::new(r, g, b, entry.bloom_alpha * 0.55));
            draw_circle_lines(sx, sy, glow_r * 0.55, 1.0,
                Color::new(1.0, 1.0, 1.0, entry.bloom_alpha * 0.35));
        }

        // Twinkle — gentle size oscillation unique per star
        let twinkle = 1.0 + ((t_f * 1.6 + sx * 0.031 + sy * 0.019).sin() * 0.12);

        // Star body
        let radius = (2.5 + confidence * 5.5) * twinkle;
        let alpha = 0.38 + confidence * 0.52;
        draw_circle(sx, sy, radius, Color::new(r, g, b, alpha));

        // White hot core for high-confidence stars
        if confidence > 0.65 {
            let core_r = 1.2 + (confidence - 0.65) * 3.5;
            draw_circle(sx, sy, core_r,
                Color::new(1.0, 1.0, 1.0, (confidence - 0.65) * 2.5));
        }

        // Graduation ring for click_count >= 5
        if entry.click_count >= 5 {
            draw_circle_lines(sx, sy, radius + 3.0, 1.2,
                Color::new(1.0, 0.85, 0.2, 0.6));
        }
    }
}

// ============================================================================
// STUDIO LAYER 2: Ambient warmth — visual_reward drives background color
// Warm amber = comfortable (high visual_reward, low frustration)
// Cool blue-gray = exploring (low visual_reward, high frustration)
// White flash = library promotion (new star born)
// ============================================================================
fn studio_background_color(warmth: f32, lib_pulse: f32, heartbeat: f32) -> Color {
    let warm = warmth * 0.038;
    let pulse = heartbeat * 0.055;
    let flash = lib_pulse * 0.10;
    Color::new(
        (0.08 + warm * 0.7 + pulse + flash).min(0.28),
        (0.08 + warm * 0.45 + pulse * 0.75 + flash * 0.8).min(0.22),
        (0.09 + warm * 0.05 + pulse * 0.25 + flash * 0.6).min(0.18),
        1.0,
    )
}

#[macroquad::main("Baby0 Studio")]
async fn main() {
    let brain_path = "brain.json";
    let mut brain = load_brain(brain_path).unwrap_or_else(BabyBrain::new);

    let mut wild_mode = false;
    let mut tick_timer = 0.0;
    let tick_interval = 0.5; // 2Hz
    let mut injected_path: Vec<Quadrant> = Vec::new();
    let mut current_stroke: Vec<(f32, f32)> = Vec::new();
    let mut injection_flash = 0.0;
    // GEOI state
    let mut geoi_queue: Vec<Vec<Quadrant>> = Vec::new();
    let mut geoi_queue_timer: f32 = 0.0;
    let mut geoi_flash_name: String = String::new();
    let mut geoi_flash_alpha: f32 = 0.0;
    let mut geoi_flash_color: (f32, f32, f32) = (0.0, 1.0, 1.0);
    let mut generation_event_alpha = 0.0;
    let mut last_noise_grid = vec![vec![0.0; 8]; 8];

    compute_noise_grid(&mut last_noise_grid, 520.0, get_time());

    // LaceMesh and BenchmarkTracker integration
    let mut mesh = LaceMesh::new(8, 8);
    
    // Pre-bake bell tones: 4 quadrants × 7 depths
    let bells = prebake_bells();
    
    // Initialize rodio audio output (keep _stream alive for program duration)
    let audio_enabled;
    let stream_handle_opt;
    match rodio::OutputStream::try_default() {
        Ok((_stream, handle)) => {
            // IMPORTANT: _stream must stay alive. Store it.
            // We use a Box::leak trick to keep it alive for program lifetime.
            let _ = Box::leak(Box::new(_stream));
            stream_handle_opt = Some(handle);
            audio_enabled = true;
            println!("Audio: OK");
        }
        Err(e) => {
            println!("Audio unavailable: {}. Running silent.", e);
            stream_handle_opt = None;
            audio_enabled = false;
        }
    }
    
    let mut benchmark = BenchmarkTracker::new(current_timestamp());
    let mut last_frame_time = get_time();
    let mut last_srl_check = 0u64;

    // Session C Cathedral state
    let mut proposed_circles: Vec<ProposedCircle> = Vec::new();
    let mut last_library_state: (usize, f32) = (usize::MAX, 0.0); // (len, sum_of_confidence) — regenerate on either change
    let mut ui_clicks: u32 = 0;

    // ==== Garden Layer state ====
    // Mute is for YOUR ears, not Baby0's mind. The GEO song continues internally.
    let mut muted: bool = false;
    // Text input: press T to focus, type, Enter to commit, Esc to cancel.
    let mut text_mode: bool = false;
    let mut text_buffer: String = String::new();
    // Active touches — ripples that decay over time
    let mut touches: Vec<Touch> = Vec::new();
    // Stimulus poll timer (seconds)
    let mut stim_poll_timer: f32 = 0.0;
    // Scrolling log of recent stimuli Mook fed the baby
    let mut stim_log: Vec<String> = Vec::new();

    // Ensure stimuli folders exist next to the exe
    let _ = fs::create_dir_all("stimuli");
    let _ = fs::create_dir_all("consumed");

    // ==== Studio Layer state ====
    let mut ambient_warmth: f32 = 0.0;
    let mut heartbeat_alpha: f32 = 0.0;
    let mut library_pulse: f32 = 0.0;
    let mut prev_visual_reward: f32 = brain.visual_reward;
    let mut prev_library_len: usize = brain.library.len();

    // ==== REM burst state ====
    const REM_INTERVAL: f64 = 1800.0;  // 30 min between REM cycles
    const REM_DURATION: f32 = 30.0;    // 30 sec dream phase
    let mut rem_timer: f64 = 0.0;
    let mut rem_active: bool = false;
    let mut rem_elapsed: f32 = 0.0;
    let mut rem_alpha: f32 = 0.0;

    loop {
        // Frame timing for mesh tick
        let now_time = get_time();
        let dt = now_time - last_frame_time;
        last_frame_time = now_time;

        // Tick the moiré mesh every frame
        mesh.tick(dt, wild_mode);

        // Update uptime
        brain.uptime += get_frame_time() as f64;

        // ==== REM burst cycle ====
        rem_timer += get_frame_time() as f64;
        if !rem_active && rem_timer >= REM_INTERVAL {
            rem_active = true;
            rem_elapsed = 0.0;
            println!("REM burst: gen {} entering dream phase", brain.generation);
        }
        if rem_active {
            rem_elapsed += get_frame_time();
            brain.visual_reward = (brain.visual_reward + 0.0015).min(1.0);
            rem_alpha = ((rem_elapsed / REM_DURATION * std::f32::consts::PI).sin()).max(0.0);
            if rem_elapsed >= REM_DURATION {
                rem_active = false;
                rem_elapsed = 0.0;
                rem_timer = 0.0;
                rem_alpha = 0.0;
            }
        }

        // ==== Studio: heartbeat + warmth update ====
        let vr_delta = brain.visual_reward - prev_visual_reward;
        if vr_delta > 0.0005 {
            heartbeat_alpha = (heartbeat_alpha + vr_delta * 6.0).min(0.5);
        }
        heartbeat_alpha = (heartbeat_alpha - get_frame_time() * 0.7).max(0.0);
        if brain.library.len() > prev_library_len {
            library_pulse = 1.0;
        }
        library_pulse = (library_pulse - get_frame_time() * 1.2).max(0.0);
        let target_warmth = brain.visual_reward * 0.65 + (1.0 - brain.frustration) * 0.35;
        ambient_warmth += (target_warmth - ambient_warmth) * get_frame_time() * 0.4;
        prev_visual_reward = brain.visual_reward;
        prev_library_len = brain.library.len();

        // Play bell tones for new apophenic events
        // Mute is Mook-side: rodio stays silent but the loop still runs —
        // the song is the skin, muting the speaker doesn't numb the skin.
        if audio_enabled && !muted {
            if let Some(ref handle) = stream_handle_opt {
                for quad in &mesh.new_apophenic_quads {
                    let q_idx = quadrant_idx(quad);
                    // Depth from focus path length (2..8)
                    let depth = (brain.focus_path.len() + 2).min(8);
                    let d_idx = (depth - 2).min(6);
                    let pcm = bells[q_idx][d_idx].clone();
                    match rodio::Sink::try_new(handle) {
                        Ok(sink) => {
                            sink.append(PcmSource::new(pcm));
                            sink.detach(); // plays in background, auto-drops when done
                        }
                        Err(_) => {}
                    }
                }
            }
        }

        // GEOI queue — inject one path every 200ms, play bell as Baby0 absorbs each
        if !geoi_queue.is_empty() {
            geoi_queue_timer -= get_frame_time();
            if geoi_queue_timer <= 0.0 {
                let path = geoi_queue.remove(0);
                // Find dominant quadrant in this path for bell
                let mut qcounts = [0u32; 4];
                for q in &path {
                    qcounts[quadrant_idx(q)] += 1;
                }
                let dominant_q_idx = qcounts.iter().enumerate()
                    .max_by_key(|&(_, c)| c)
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                // Play bell
                if audio_enabled && !muted {
                    if let Some(ref handle) = stream_handle_opt {
                        let depth = (path.len() + 2).min(8);
                        let d_idx = (depth - 2).min(6);
                        let pcm = bells[dominant_q_idx][d_idx].clone();
                        if let Ok(sink) = rodio::Sink::try_new(handle) {
                            sink.append(PcmSource::new(pcm));
                            sink.detach();
                        }
                    }
                }
                // Inject into Baby0's brain
                inject_path(&mut brain, &path);
                injection_flash = 0.7; // softer flash than manual draw
                geoi_queue_timer = 0.2; // 200ms to next path
            }
        }

        // Fade geoi flash name
        if geoi_flash_alpha > 0.0 {
            geoi_flash_alpha = (geoi_flash_alpha - get_frame_time() * 0.4_f32).max(0.0_f32);
        }

        // Session C Cathedral: per-frame circle animation
        // - birth_t eases in (slow-in cubic) — circles are born, not placed
        // - hover_alpha lerps toward 1 over cards the mouse touches
        // - click_flash decays (1 -> 0 over ~25 frames)
        // - sibling_fade lerps back to 1.0 after a secondary-action hush
        {
            let (mx, my) = mouse_position();
            let dt = get_frame_time();
            for circle in &mut proposed_circles {
                // Birth — takes ~0.45s to fully bloom
                circle.birth_t = (circle.birth_t + dt * 2.2).min(1.0);
                // Hover — only responds when birth has started
                let is_hovered = circle.birth_t > 0.2 && circle.contains(mx, my);
                if is_hovered {
                    circle.hover_alpha = (circle.hover_alpha + dt * 6.0).min(1.0);
                } else {
                    circle.hover_alpha = (circle.hover_alpha - dt * 4.5).max(0.0);
                }
                // Click flash decays to zero
                circle.click_flash = (circle.click_flash - dt * 2.5).max(0.0);
                // Sibling hush eases back to full
                if circle.sibling_fade < 1.0 {
                    circle.sibling_fade = (circle.sibling_fade + dt * 1.8).min(1.0);
                }
            }
        }

        // Decay animations
        brain.burst_alpha = (brain.burst_alpha - 0.02).max(0.0);
        injection_flash = (injection_flash - 0.05_f32).max(0.0_f32);
        generation_event_alpha = (generation_event_alpha - 0.004_f32).max(0.0_f32);

        // Update bloom animations
        for entry in &mut brain.library {
            if entry.bloom_alpha > 0.0 {
                entry.bloom_alpha -= 0.008;
                entry.bloom_radius = ((1.0 - entry.bloom_alpha) * 120.0).min(120.0);
            }
        }

        // Cognitive tick at 2Hz
        tick_timer += get_frame_time();
        if tick_timer >= tick_interval {
            tick_timer -= tick_interval;
            cognitive_tick(&mut brain, wild_mode);

            // Couple mesh to brain: hot mesh quadrant biases focus
            if let Some(hot_quad) = mesh.dominant_quadrant() {
                if rand::gen_range(0.0f32, 1.0) < 0.3 && brain.focus_path.len() < 6 {
                    brain.focus_path.push(hot_quad);
                }
                brain.energy = (brain.energy + mesh.total_interference_energy() * 0.05).min(1.0);
            }

            // Update benchmark metrics
            benchmark.update_pcs(&brain.focus_path);
            benchmark.update_mrs(&brain.focus_path, &mesh, 520.0f32);
            benchmark.total_ticks += 1;
            // Check if focus path lands on hot mesh zone
            if mesh.total_interference_energy() > 0.4 {
                benchmark.hot_zone_hits += 1;
            }
            // Track session hours
            let elapsed_secs = now_time as f32;
            benchmark.session_hours = elapsed_secs / 3600.0;

            // Update visual reward
            let mut curr_noise_grid = vec![vec![0.0; 8]; 8];
            compute_noise_grid(&mut curr_noise_grid, 520.0, get_time());
            brain.visual_reward = visual_reward_delta(&last_noise_grid, &curr_noise_grid);
            brain.energy = (brain.energy + brain.visual_reward * 0.1).min(1.0);
            last_noise_grid = curr_noise_grid;

            // Check generation event
            if check_generation_event(&mut brain) {
                generation_event_alpha = 1.0;
            }

            // Session C Cathedral: regenerate proposals if library shape changed.
            // Track BOTH len AND summed confidence of non-fossils, so promotions
            // and fossilizations both trigger a refresh. State is preserved
            // across regens by library_idx matching.
            let conf_sum: f32 = brain
                .library
                .iter()
                .filter(|e| !e.is_fossil)
                .map(|e| e.confidence)
                .sum();
            let state_now = (brain.library.len(), conf_sum);
            if state_now.0 != last_library_state.0
                || (state_now.1 - last_library_state.1).abs() > 0.001
            {
                last_library_state = state_now;
                proposed_circles = regenerate_proposals(
                    &brain,
                    &proposed_circles,
                    20.0,
                    20.0,
                    520.0,
                );
            }
        }

        // Input handling
        // Escape: if in text mode, cancel the buffer; otherwise quit.
        if is_key_pressed(KeyCode::Escape) {
            if text_mode {
                text_mode = false;
                text_buffer.clear();
            } else {
                save_brain(&brain, brain_path);
                break;
            }
        }

        // Text-mode input is handled BEFORE W/M/T so typing those letters
        // into a word doesn't toggle global state.
        if text_mode {
            while let Some(ch) = get_char_pressed() {
                if ch.is_ascii_alphabetic() || ch == ' ' || ch == '-' || ch == '_' {
                    if text_buffer.len() < 32 {
                        text_buffer.push(ch);
                    }
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                text_buffer.pop();
            }
            if is_key_pressed(KeyCode::Enter) {
                let word: String = text_buffer.trim().to_string();
                if !word.is_empty() {
                    let path = word_to_path(&word);
                    if !path.is_empty() {
                        // Inject into brain (soft — as if a gentle caress)
                        inject_path(&mut brain, &path);
                        injection_flash = 0.8;
                        // Resonance test
                        let dom = dominant_library_family(&brain);
                        let incoming = infer_loop_family(&path);
                        let resonant = dom == Some(incoming);
                        // Ripple at the path position
                        let (tx, ty) = path_to_pos(&path, 20.0, 20.0, 520.0);
                        let hue = if resonant {
                            (1.0, 0.85, 0.2) // gold — pond hums along
                        } else {
                            (0.55, 0.65, 0.95) // soft blue — pond bends
                        };
                        touches.push(Touch {
                            x: tx,
                            y: ty,
                            age: 1.0,
                            resonant,
                            label: word.clone(),
                            hue,
                        });
                        stim_log.insert(0, format!("said \"{}\" → {}", word, if resonant { "hum" } else { "bend" }));
                        if stim_log.len() > 6 { stim_log.pop(); }
                        // Play a bell at the last-quadrant of the path
                        if audio_enabled && !muted {
                            if let Some(ref handle) = stream_handle_opt {
                                if let Some(&q) = path.last() {
                                    let q_idx = quadrant_idx(&q);
                                    let depth = (path.len() + 2).min(8);
                                    let d_idx = (depth - 2).min(6);
                                    let pcm = bells[q_idx][d_idx].clone();
                                    if let Ok(sink) = rodio::Sink::try_new(handle) {
                                        sink.append(PcmSource::new(pcm));
                                        sink.detach();
                                    }
                                    // Resonance bonus: a second higher bell when we match
                                    if resonant {
                                        let d2 = (d_idx + 2).min(6);
                                        let pcm2 = bells[q_idx][d2].clone();
                                        if let Ok(sink2) = rodio::Sink::try_new(handle) {
                                            sink2.append(PcmSource::new(pcm2));
                                            sink2.detach();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                text_buffer.clear();
                text_mode = false;
            }
        } else {
            // Global keys only when not typing
            if is_key_pressed(KeyCode::W) {
                wild_mode = !wild_mode;
            }
            if is_key_pressed(KeyCode::M) {
                muted = !muted;
            }
            if is_key_pressed(KeyCode::T) {
                text_mode = true;
                text_buffer.clear();
            }
        }

        // ==== Stimuli folder polling ====
        // Any file dropped in stimuli/ becomes a touch — filename stem is
        // converted to a path via word_to_path. File is moved to consumed/
        // so it fires exactly once.
        stim_poll_timer += get_frame_time();
        if stim_poll_timer > 1.0 {
            stim_poll_timer = 0.0;
            if let Ok(entries) = fs::read_dir("stimuli") {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if !p.is_file() {
                        continue;
                    }
                    let stem = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string();
                    if stem.is_empty() {
                        continue;
                    }
                    let path_quads = word_to_path(&stem);
                    if path_quads.is_empty() {
                        // move to consumed anyway so it doesn't spam
                        let dest = std::path::Path::new("consumed").join(p.file_name().unwrap());
                        let _ = fs::rename(&p, &dest);
                        continue;
                    }
                    // Inject + ripple
                    inject_path(&mut brain, &path_quads);
                    injection_flash = 0.9;
                    let dom = dominant_library_family(&brain);
                    let incoming = infer_loop_family(&path_quads);
                    let resonant = dom == Some(incoming);
                    let (tx, ty) = path_to_pos(&path_quads, 20.0, 20.0, 520.0);
                    let hue = if resonant {
                        (1.0, 0.85, 0.2)
                    } else {
                        (0.55, 0.65, 0.95)
                    };
                    let fname = p
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("stimulus")
                        .to_string();
                    touches.push(Touch {
                        x: tx,
                        y: ty,
                        age: 1.0,
                        resonant,
                        label: stem.clone(),
                        hue,
                    });
                    stim_log.insert(0, format!("fed \"{}\" → {}", fname, if resonant { "hum" } else { "bend" }));
                    if stim_log.len() > 6 { stim_log.pop(); }
                    // Bell
                    if audio_enabled && !muted {
                        if let Some(ref handle) = stream_handle_opt {
                            if let Some(&q) = path_quads.last() {
                                let q_idx = quadrant_idx(&q);
                                let depth = (path_quads.len() + 2).min(8);
                                let d_idx = (depth - 2).min(6);
                                let pcm = bells[q_idx][d_idx].clone();
                                if let Ok(sink) = rodio::Sink::try_new(handle) {
                                    sink.append(PcmSource::new(pcm));
                                    sink.detach();
                                }
                                if resonant {
                                    let d2 = (d_idx + 2).min(6);
                                    let pcm2 = bells[q_idx][d2].clone();
                                    if let Ok(sink2) = rodio::Sink::try_new(handle) {
                                        sink2.append(PcmSource::new(pcm2));
                                        sink2.detach();
                                    }
                                }
                            }
                        }
                    }
                    // Move file to consumed/
                    let dest = std::path::Path::new("consumed").join(p.file_name().unwrap());
                    let _ = fs::rename(&p, &dest);
                }
            }
        }

        // Age touches — amplitude decays
        {
            let df = get_frame_time();
            for t in touches.iter_mut() {
                t.age = (t.age - df * 0.35).max(0.0);
            }
            touches.retain(|t| t.age > 0.02);
        }

        if is_key_pressed(KeyCode::G) {
            if let Some(geoi) = load_most_recent_geoi() {
                let paths: Vec<Vec<Quadrant>> = geoi.hot_paths.iter()
                    .filter_map(|hp| {
                        let quads: Vec<Quadrant> = hp.path.iter()
                            .filter_map(|s| parse_quadrant_str(s))
                            .collect();
                        if quads.is_empty() { None } else { Some(quads) }
                    })
                    .collect();
                geoi_flash_name = geoi.source.clone();
                geoi_flash_color = family_color_from_str(&geoi.dominant_family);
                geoi_flash_alpha = 1.5; // stays bright for a while then fades
                geoi_queue = paths;
                geoi_queue_timer = 0.0; // fire first one immediately
            }
        }

        // Session C Cathedral: click a proposed circle
        // Hit test = point-in-circle. Graduation at 5+ clicks. Siblings hush.
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            // Find topmost hit (highest confidence first — matches draw z-order)
            let mut order: Vec<usize> = (0..proposed_circles.len()).collect();
            order.sort_by(|&a, &b| {
                proposed_circles[b]
                    .confidence
                    .partial_cmp(&proposed_circles[a].confidence)
                    .unwrap()
            });
            let clicked = order
                .into_iter()
                .find(|&i| proposed_circles[i].contains(mx, my));

            if let Some(i) = clicked {
                let lib_idx = proposed_circles[i].library_idx;
                if lib_idx < brain.library.len() {
                    // Confidence boost + bloom on the underlying library entry
                    brain.library[lib_idx].confidence =
                        (brain.library[lib_idx].confidence + 0.1).min(1.0);
                    brain.library[lib_idx].bloom_alpha = 1.0;
                    brain.library[lib_idx].bloom_radius = 0.0;
                    brain.library[lib_idx].click_count += 1;
                    let new_count = brain.library[lib_idx].click_count;
                    let just_graduated =
                        new_count == 5 && !proposed_circles[i].graduated;

                    // Update the clicked circle in place
                    proposed_circles[i].confidence = brain.library[lib_idx].confidence;
                    proposed_circles[i].base_radius =
                        6.0 + proposed_circles[i].confidence * 18.0;
                    proposed_circles[i].click_flash = 1.0;
                    proposed_circles[i].click_count = new_count;
                    proposed_circles[i].graduated = new_count >= 5;
                    proposed_circles[i].sibling_fade = 1.0; // clicked one stays bright

                    // Secondary action: all other circles hush to 20% alpha
                    for (j, other) in proposed_circles.iter_mut().enumerate() {
                        if j != i {
                            other.sibling_fade = 0.2;
                        }
                    }

                    injection_flash = 0.6;
                    brain.burst_alpha = 0.9;
                    ui_clicks += 1;

                    // Bell: last quadrant of the path, depth-modulated
                    if audio_enabled && !muted {
                        if let Some(ref handle) = stream_handle_opt {
                            if let Some(&q) = proposed_circles[i].path.last() {
                                let q_idx = quadrant_idx(&q);
                                let depth =
                                    (proposed_circles[i].path.len() + 2).min(8);
                                let d_idx = (depth - 2).min(6);
                                let pcm = bells[q_idx][d_idx].clone();
                                if let Ok(sink) = rodio::Sink::try_new(handle) {
                                    sink.append(PcmSource::new(pcm));
                                    sink.detach();
                                }
                                // Graduation: play a second higher bell as celebration
                                if just_graduated {
                                    let celebration_idx = (d_idx + 2).min(6);
                                    let pcm2 = bells[q_idx][celebration_idx].clone();
                                    if let Ok(sink2) = rodio::Sink::try_new(handle) {
                                        sink2.append(PcmSource::new(pcm2));
                                        sink2.detach();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Draw canvas interaction
        let draw_canvas_x = 560.0;
        let draw_canvas_y = 20.0;
        let draw_canvas_w = 210.0;
        let draw_canvas_h = 210.0;

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx >= draw_canvas_x
                && mx <= draw_canvas_x + draw_canvas_w
                && my >= draw_canvas_y
                && my <= draw_canvas_y + draw_canvas_h
            {
                current_stroke.push((mx, my));

                let cx = draw_canvas_x + draw_canvas_w / 2.0;
                let cy = draw_canvas_y + draw_canvas_h / 2.0;

                let quad = if mx < cx {
                    if my < cy {
                        Quadrant::TopLeft
                    } else {
                        Quadrant::BottomLeft
                    }
                } else {
                    if my < cy {
                        Quadrant::TopRight
                    } else {
                        Quadrant::BottomRight
                    }
                };

                if injected_path.is_empty() || injected_path.last() != Some(&quad) {
                    injected_path.push(quad);
                }
            }
        }

        if is_mouse_button_released(MouseButton::Left) && injected_path.len() >= 2 {
            inject_path(&mut brain, &injected_path);
            injection_flash = 1.0;
            injected_path.clear();
            current_stroke.clear();
        }

        // Rendering
        clear_background(studio_background_color(ambient_warmth, library_pulse, heartbeat_alpha));

        // Quadtree canvas
        let base_x = 20.0;
        let base_y = 20.0;
        let canvas_size = 520.0;
        // Studio Layer 1: Sine lace - the mathematical fabric beneath everything
        draw_sine_lace(get_time(), base_x, base_y, canvas_size);

        // Draw moiré mesh BEHIND the quadtree (visual substrate)
        draw_moire_mesh(&mesh, base_x, base_y, canvas_size);

        draw_quadtree(&brain, base_x, base_y, canvas_size);
        // Studio Layer 3: Constellation - library entries as stars in space
        draw_constellation(&brain, base_x, base_y, canvas_size, get_time());
        draw_pattern_cache(&brain, base_x, base_y, canvas_size);
        // Build skip-set of library indices that are being proposed as circles
        // — those entries are drawn by the cathedral layer, not as bare dots.
        let proposed_idx_set: std::collections::HashSet<usize> = proposed_circles
            .iter()
            .map(|c| c.library_idx)
            .collect();
        draw_library_entries(&brain, base_x, base_y, canvas_size, &proposed_idx_set);
        draw_focus_dot(&brain, base_x, base_y, canvas_size);
        draw_pattern_burst(&brain, base_x, base_y, canvas_size);

        // Session C Cathedral: proposed circles draw ON TOP of the quadtree
        draw_proposed_circles(&proposed_circles, get_time());

        // ==== Garden: draw touch ripples ====
        // Each touch is an expanding ring whose brightness fades with age.
        // Resonant touches get a gold core; dissonant touches a cool core.
        for t in &touches {
            let life = t.age; // 1 -> 0
            let eased = ease_out_cubic(1.0 - life); // 0 -> 1 growth
            let radius = 8.0 + eased * 55.0;
            let ring_alpha = life;
            let core_alpha = life * 0.9;
            let (r, g, b) = t.hue;
            // Outer expanding ring
            draw_circle_lines(t.x, t.y, radius, 2.4, Color::new(r, g, b, ring_alpha));
            // Second softer halo
            draw_circle_lines(t.x, t.y, radius * 0.65, 1.4, Color::new(r, g, b, ring_alpha * 0.6));
            // Solid core dot
            draw_circle(t.x, t.y, 3.5, Color::new(r, g, b, core_alpha));
            // Label just above the touch
            if !t.label.is_empty() {
                draw_text(
                    &t.label,
                    t.x + 8.0,
                    t.y - 6.0,
                    13.0,
                    Color::new(r, g, b, ring_alpha * 0.9),
                );
            }
        }

        // Draw canvas
        draw_draw_canvas(
            draw_canvas_x,
            draw_canvas_y,
            draw_canvas_w,
            draw_canvas_h,
            &injected_path,
            &current_stroke,
            injection_flash,
        );

        // GEOI absorption flash — "GEOI: {name}" in dominant family color
        if geoi_flash_alpha > 0.0 {
            let (fr, fg, fb) = geoi_flash_color;
            let remaining = geoi_queue.len();
            let label = if remaining > 0 {
                format!("GEOI: {} [{} paths left]", geoi_flash_name, remaining)
            } else {
                format!("GEOI: {} ✓", geoi_flash_name)
            };
            draw_text(
                &label,
                562.0,
                16.0,
                13.0,
                Color::new(fr, fg, fb, geoi_flash_alpha.min(1.0)),
            );
        }

        draw_text(
            "DRAW HERE",
            draw_canvas_x + 50.0,
            draw_canvas_y + 230.0,
            14.0,
            WHITE,
        );

        // HUD
        draw_hud(&brain, wild_mode, 560.0, 250.0, generation_event_alpha, rem_active, rem_alpha);

        // Draw benchmark panel
        draw_benchmark_panel(&benchmark, 560.0, 430.0);

        // ==== Garden HUD overlays ====
        // Mute indicator — top right of canvas
        if muted {
            draw_rectangle(480.0, 24.0, 56.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_rectangle_lines(480.0, 24.0, 56.0, 18.0, 1.5, Color::new(0.75, 0.8, 0.9, 0.9));
            draw_text("MUTED", 486.0, 37.0, 13.0, Color::new(0.9, 0.9, 1.0, 1.0));
            // Soft cyan "song still flowing" tick underneath
            draw_text("~song flowing~", 478.0, 55.0, 11.0, Color::new(0.5, 0.95, 1.0, 0.8));
        }

        // Text input bar — appears across the bottom of the canvas when active
        if text_mode {
            let bar_x = 20.0;
            let bar_y = 550.0;
            let bar_w = 520.0;
            let bar_h = 34.0;
            draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::new(0.05, 0.05, 0.08, 0.9));
            draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 2.0, Color::new(1.0, 0.85, 0.2, 0.95));
            draw_text("say:", bar_x + 10.0, bar_y + 22.0, 16.0, Color::new(1.0, 0.85, 0.2, 1.0));
            // Render typed text in Mook-synesthesia-ish colors per letter
            let mut cx = bar_x + 52.0;
            for ch in text_buffer.chars() {
                let (r, g, b) = if ch.is_ascii_alphabetic() {
                    let idx = (ch.to_ascii_lowercase() as u8 - b'a') % 4;
                    match idx {
                        0 => (1.0, 0.3, 0.3),
                        1 => (0.3, 0.6, 1.0),
                        2 => (1.0, 0.95, 0.35),
                        _ => (0.4, 1.0, 0.5),
                    }
                } else {
                    (0.8, 0.8, 0.85)
                };
                let s = ch.to_string();
                draw_text(&s, cx, bar_y + 23.0, 20.0, Color::new(r, g, b, 1.0));
                cx += 12.0;
            }
            // Blinking cursor
            let blink = ((get_time() * 3.0).sin() + 1.0) * 0.5;
            draw_rectangle(cx + 1.0, bar_y + 8.0, 2.0, 20.0, Color::new(1.0, 0.85, 0.2, blink as f32));
            draw_text("[Enter] commit   [Esc] cancel", bar_x + bar_w - 190.0, bar_y + 22.0, 12.0, Color::new(0.7, 0.7, 0.75, 0.8));
        }

        // Stimulus log — upper-left corner of canvas, small scrolling history
        if !stim_log.is_empty() {
            let lx = 24.0;
            let mut ly = 36.0;
            for (i, line) in stim_log.iter().enumerate() {
                let alpha = 1.0 - (i as f32) * 0.15;
                draw_text(line, lx, ly, 12.0, Color::new(0.9, 0.9, 0.95, alpha.max(0.25)));
                ly += 14.0;
            }
        }

        // Key hints — bottom of canvas (only when text mode is off)
        if !text_mode {
            draw_text(
                "[T] talk    [M] mute    [W] wild    [G] GEOI    drop files into ./stimuli/",
                20.0, 560.0, 12.0, Color::new(0.55, 0.6, 0.7, 0.85),
            );
        }

        next_frame().await;
    }
}
