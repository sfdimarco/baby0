// ============================================================================
// LACEMESH STRUCT & IMPLEMENTATION
// Insert this BEFORE the main() function in main.rs
// ============================================================================

#[derive(Clone, Debug)]
struct MeshNode {
    rest_x: f32,    // equilibrium position
    rest_y: f32,
    cur_x: f32,     // current displaced position
    cur_y: f32,
    vel_x: f32,     // velocity for wave propagation
    vel_y: f32,
}

#[derive(Clone, Debug)]
struct LaceMesh {
    width: usize,           // grid dimensions (use 8x8)
    height: usize,
    layer_a: Vec<MeshNode>, // foreground veil — phase_a
    layer_b: Vec<MeshNode>, // background veil — offset by half cell
    phase_a: f64,           // current phase, advances each tick
    phase_b: f64,           // advances at 1.07x rate (irrational beat)
    spring_k: f32,          // spring constant (use 0.15)
    damping: f32,           // velocity damping (use 0.92)
    interference_map: Vec<f32>, // width*height values, 0.0-1.0
    heat_map: Vec<f32>,         // accumulated heat at each cell
    apophenic_events: Vec<(f32, f32, f32)>, // (x, y, alpha) for rendering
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
                layer_a.push(MeshNode { 
                    rest_x: rx, rest_y: ry,
                    cur_x: rx, cur_y: ry,
                    vel_x: 0.0, vel_y: 0.0 
                });
                // Layer B offset by half-cell (the moiré offset)
                let ox = rx + 0.5 / (width as f32);
                let oy = ry + 0.5 / (height as f32);
                layer_b.push(MeshNode {
                    rest_x: ox.min(1.0), rest_y: oy.min(1.0),
                    cur_x: ox.min(1.0), cur_y: oy.min(1.0),
                    vel_x: 0.0, vel_y: 0.0
                });
            }
        }
        
        LaceMesh {
            width, height,
            layer_a, layer_b,
            phase_a: 0.0,
            phase_b: 0.0,
            spring_k: 0.15,
            damping: 0.92,
            interference_map: vec![0.0; n],
            heat_map: vec![0.0; n],
            apophenic_events: Vec::new(),
        }
    }
    
    fn tick(&mut self, dt: f64, wild_mode: bool) {
        self.phase_a += dt * 0.3;
        self.phase_b += dt * 0.3 * 1.07; // irrational beat ratio
        
        let w = self.width;
        let h = self.height;
        let speed = if wild_mode { 3.0 } else { 1.0 };
        
        // Animate layer A with sinusoidal displacement
        for row in 0..h {
            for col in 0..w {
                let idx = row * w + col;
                let node = &mut self.layer_a[idx];
                let wave = ((col as f64 * 0.8 + self.phase_a * speed) as f32).sin()
                         * ((row as f64 * 0.6 - self.phase_a * 0.7 * speed) as f32).cos();
                node.cur_x = node.rest_x + wave * 0.04;
                node.cur_y = node.rest_y + wave * 0.03;
            }
        }
        
        // Animate layer B with offset phase
        for row in 0..h {
            for col in 0..w {
                let idx = row * w + col;
                let node = &mut self.layer_b[idx];
                let wave = ((col as f64 * 0.8 + self.phase_b * speed) as f32).sin()
                         * ((row as f64 * 0.6 - self.phase_b * 0.7 * speed) as f32).cos();
                node.cur_x = node.rest_x + wave * 0.04;
                node.cur_y = node.rest_y + wave * 0.03;
            }
        }
        
        // Compute interference: distance between corresponding layer A and B nodes
        let mut new_heat = self.heat_map.clone();
        for i in 0..w * h {
            let a = &self.layer_a[i];
            let b = &self.layer_b[i];
            let dx = a.cur_x - b.cur_x;
            let dy = a.cur_y - b.cur_y;
            let dist = (dx * dx + dy * dy).sqrt();
            // Interference is highest when layers are CLOSEST (most overlap)
            let interference = (1.0 - (dist * 8.0).min(1.0)).max(0.0);
            self.interference_map[i] = interference;
            
            // Heat accumulates in high-interference zones
            if interference > 0.7 {
                new_heat[i] = (new_heat[i] + 0.15).min(1.0);
            } else {
                new_heat[i] = (new_heat[i] - 0.02).max(0.0); // decay
            }
            
            // Apophenic moment: heat crosses 0.85 threshold
            if new_heat[i] >= 0.85 && self.heat_map[i] < 0.85 {
                let ax = i % w;
                let ay = i / w;
                let px = ax as f32 / w as f32;
                let py = ay as f32 / h as f32;
                self.apophenic_events.push((px, py, 1.0));
            }
        }
        self.heat_map = new_heat;
        
        // Decay apophenic events
        self.apophenic_events.retain_mut(|e| {
            e.2 -= 0.008;
            e.2 > 0.01
        });
    }
    
    fn dominant_quadrant(&self) -> Option<Quadrant> {
        // Find quadrant with highest average heat
        let w = self.width;
        let h = self.height;
        let half_w = w / 2;
        let half_h = h / 2;
        
        let mut tl = 0.0f32;
        let mut tr = 0.0f32;
        let mut bl = 0.0f32;
        let mut br = 0.0f32;
        let mut cnt = 0.0f32;
        
        for row in 0..h {
            for col in 0..w {
                let v = self.heat_map[row * w + col];
                if row < half_h && col < half_w { tl += v; }
                else if row < half_h { tr += v; }
                else if col < half_w { bl += v; }
                else { br += v; }
                cnt += 1.0;
            }
        }
        
        let cell = cnt / 4.0;
        if cell <= 0.0 { return None; }
        
        let max = tl.max(tr).max(bl).max(br);
        if max < 0.1 { return None; }
        
        if max == tl { Some(Quadrant::TopLeft) }
        else if max == tr { Some(Quadrant::TopRight) }
        else if max == bl { Some(Quadrant::BottomLeft) }
        else { Some(Quadrant::BottomRight) }
    }
    
    fn total_interference_energy(&self) -> f32 {
        self.interference_map.iter().sum::<f32>() / self.interference_map.len() as f32
    }
}
