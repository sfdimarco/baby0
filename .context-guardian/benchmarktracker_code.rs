// ============================================================================
// BENCHMARKTRACKER STRUCT & IMPLEMENTATION
// Insert this BEFORE the main() function in main.rs
// ============================================================================

#[derive(Clone, Debug)]
struct BenchmarkTracker {
    // Session info
    session_start_secs: u64,
    
    // 1. IDR — Interference Detection Rate
    total_ticks: u32,
    hot_zone_hits: u32,          // focus path landed on hot mesh cell
    
    // 2. PCS — Path Coherence Score (LCS similarity between consecutive paths)
    prev_focus_path: Vec<Quadrant>,
    pcs_history: Vec<f32>,       // last 20 coherence values
    
    // 3. AMR — Apophenic Moments per Hour (spontaneous library promotions)
    spontaneous_promotions: u32,
    injected_promotions: u32,
    session_hours: f32,
    
    // 4. LFE — Loop Family Entropy
    family_counts: [u32; 6],     // [GateOff, YLoop, XLoop, DiagLoop, ZLoop, GateOn]
    
    // 5. GV — Generation Velocity (seconds to fill library to 10)
    gen_start_secs: u64,
    gen_velocities: Vec<f64>,
    
    // 6. MRS — Mesh Resonance Score
    mrs_history: Vec<f32>,       // correlation between focus and mesh heat
    
    // 7. SRL — Sisyphus Response Latency (ms, set to 0 when no injection pending)
    last_injection_ts: u64,
    last_srl_ms: u64,
}

impl BenchmarkTracker {
    fn new(now: u64) -> Self {
        BenchmarkTracker {
            session_start_secs: now,
            total_ticks: 0,
            hot_zone_hits: 0,
            prev_focus_path: Vec::new(),
            pcs_history: Vec::new(),
            spontaneous_promotions: 0,
            injected_promotions: 0,
            session_hours: 0.0,
            family_counts: [0u32; 6],
            gen_start_secs: now,
            gen_velocities: Vec::new(),
            mrs_history: Vec::new(),
            last_injection_ts: 0,
            last_srl_ms: 0,
        }
    }
    
    fn lcs_similarity(a: &[Quadrant], b: &[Quadrant]) -> f32 {
        if a.is_empty() && b.is_empty() { return 1.0; }
        if a.is_empty() || b.is_empty() { return 0.0; }
        
        let max_len = a.len().max(b.len()) as f32;
        let mut lcs_len = 0;
        let mut ai = 0;
        let mut bi = 0;
        
        while ai < a.len() && bi < b.len() {
            if a[ai] == b[bi] {
                lcs_len += 1;
                ai += 1;
                bi += 1;
            } else if ai < a.len() {
                ai += 1;
            } else {
                bi += 1;
            }
        }
        
        (lcs_len as f32) / max_len
    }
    
    fn loop_family_entropy(counts: &[u32; 6]) -> f32 {
        let total: u32 = counts.iter().sum();
        if total == 0 { return 0.0; }
        
        let total_f = total as f32;
        let mut entropy = 0.0f32;
        
        for &count in counts {
            if count > 0 {
                let p = count as f32 / total_f;
                entropy -= p * p.log2();
            }
        }
        
        entropy
    }
    
    fn update_pcs(&mut self, current_path: &[Quadrant]) {
        let pcs = Self::lcs_similarity(&self.prev_focus_path, current_path);
        self.pcs_history.push(pcs);
        if self.pcs_history.len() > 20 {
            self.pcs_history.remove(0);
        }
        self.prev_focus_path = current_path.to_vec();
    }
    
    fn update_mrs(&mut self, focus_path: &[Quadrant], mesh: &LaceMesh, _canvas_size: f32) {
        if focus_path.is_empty() || mesh.width == 0 || mesh.height == 0 {
            self.mrs_history.push(0.0);
            if self.mrs_history.len() > 20 {
                self.mrs_history.remove(0);
            }
            return;
        }
        
        // Determine which quadrant the focus path is in
        let focus_quad = focus_path.last().copied();
        if focus_quad.is_none() {
            self.mrs_history.push(0.0);
            if self.mrs_history.len() > 20 {
                self.mrs_history.remove(0);
            }
            return;
        }
        
        // Find mesh quadrant with highest heat
        let mesh_hot_quad = mesh.dominant_quadrant();
        
        // MRS = 1.0 if they match, 0.0 otherwise, smoothed over history
        let match_score = if focus_quad == mesh_hot_quad { 1.0f32 } else { 0.0f32 };
        self.mrs_history.push(match_score);
        if self.mrs_history.len() > 20 {
            self.mrs_history.remove(0);
        }
    }
    
    fn idr(&self) -> f32 {
        if self.total_ticks == 0 { return 0.0; }
        self.hot_zone_hits as f32 / self.total_ticks as f32
    }
    
    fn avg_pcs(&self) -> f32 {
        if self.pcs_history.is_empty() { return 0.0; }
        self.pcs_history.iter().sum::<f32>() / self.pcs_history.len() as f32
    }
    
    fn amr(&self) -> f32 {
        let hours = self.session_hours.max(0.01);
        self.spontaneous_promotions as f32 / hours
    }
    
    fn lfe(&self) -> f32 {
        Self::loop_family_entropy(&self.family_counts)
    }
    
    fn avg_mrs(&self) -> f32 {
        if self.mrs_history.is_empty() { return 0.0; }
        self.mrs_history.iter().sum::<f32>() / self.mrs_history.len() as f32
    }
}
