// ============================================================================
// RENDERING FUNCTIONS
// Insert these BEFORE the main() function in main.rs
// ============================================================================

fn draw_moire_mesh(mesh: &LaceMesh, cx: f32, cy: f32, cs: f32) {
    let w = mesh.width;
    let h = mesh.height;
    let cw = cs / w as f32;
    let ch = cs / h as f32;
    
    // Draw interference heatmap as colored rectangles (very subtle, alpha ~0.12)
    for row in 0..h {
        for col in 0..w {
            let interference = mesh.interference_map[row * w + col];
            let heat = mesh.heat_map[row * w + col];
            
            if interference < 0.1 && heat < 0.05 { continue; }
            
            let px = cx + col as f32 * cw;
            let py = cy + row as f32 * ch;
            
            // Interference zones: yellow-green (the overlap color)
            let alpha = (interference * 0.18 + heat * 0.12).min(0.35);
            let r = 0.6 + heat * 0.4;
            let g = 0.9 - interference * 0.3;
            let b = 0.3 + interference * 0.4;
            draw_rectangle(px, py, cw, ch, Color::new(r, g, b, alpha));
        }
    }
    
    // Draw Layer A nodes as tiny red dots
    for node in &mesh.layer_a {
        let px = cx + node.cur_x * cs;
        let py = cy + node.cur_y * cs;
        draw_circle(px, py, 1.2, Color::new(1.0, 0.2, 0.2, 0.25));
    }
    
    // Draw Layer B nodes as tiny blue dots
    for node in &mesh.layer_b {
        let px = cx + node.cur_x * cs;
        let py = cy + node.cur_y * cs;
        draw_circle(px, py, 1.2, Color::new(0.2, 0.4, 1.0, 0.25));
    }
    
    // Draw apophenic events: expanding cyan rings
    for event in &mesh.apophenic_events {
        let px = cx + event.0 * cs;
        let py = cy + event.1 * cs;
        let alpha = event.2;
        let radius = (1.0 - alpha) * 60.0 + 5.0;
        draw_circle_lines(px, py, radius, 2.0, Color::new(0.0, 1.0, 0.9, alpha * 0.8));
        draw_circle_lines(px, py, radius * 0.6, 1.5, Color::new(0.0, 1.0, 0.9, alpha * 0.5));
    }
}

fn draw_benchmark_panel(benchmark: &BenchmarkTracker, start_x: f32, start_y: f32) {
    let line_height = 20.0f32;
    let bar_width = 120.0f32;
    let bar_height = 12.0f32;
    
    // Panel background
    draw_rectangle(start_x - 5.0, start_y - 5.0, 280.0, 160.0, Color::new(0.05, 0.05, 0.05, 0.85));
    
    // Title
    draw_text("[ BENCHMARKS ]", start_x, start_y + 15.0, 18.0, Color::WHITE);
    
    let mut y = start_y + 35.0;
    
    // 1. IDR — Interference Detection Rate
    let idr = benchmark.idr();
    draw_text(&format!("IDR"), start_x, y, 14.0, Color::WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, idr, Color::new(1.0, 0.8, 0.0, 0.8));
    draw_text(&format!("{:.0}%", idr * 100.0), start_x + 180.0, y, 12.0, Color::WHITE);
    y += line_height;
    
    // 2. PCS — Path Coherence Score
    let pcs = benchmark.avg_pcs();
    draw_text(&format!("PCS"), start_x, y, 14.0, Color::WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, pcs, Color::new(0.2, 0.8, 0.2, 0.8));
    draw_text(&format!("{:.2}", pcs), start_x + 180.0, y, 12.0, Color::WHITE);
    y += line_height;
    
    // 3. AMR — Apophenic Moments per Hour
    let amr = benchmark.amr();
    draw_text(&format!("AMR"), start_x, y, 14.0, Color::WHITE);
    draw_text(&format!("{:.1}/hr", amr), start_x + 50.0, y, 12.0, Color::new(0.9, 0.5, 0.9, 1.0));
    y += line_height;
    
    // 4. LFE — Loop Family Entropy
    let lfe = benchmark.lfe();
    draw_text(&format!("LFE"), start_x, y, 14.0, Color::WHITE);
    draw_text(&format!("{:.2} bits", lfe), start_x + 50.0, y, 12.0, Color::new(0.5, 0.9, 1.0, 1.0));
    y += line_height;
    
    // 5. GV — Generation Velocity (show first generation time)
    let gv_text = if benchmark.gen_velocities.is_empty() {
        "gen0: —".to_string()
    } else {
        format!("gen0: {:.0}s", benchmark.gen_velocities[0])
    };
    draw_text(&format!("GV"), start_x, y, 14.0, Color::WHITE);
    draw_text(&gv_text, start_x + 50.0, y, 12.0, Color::new(1.0, 0.6, 0.2, 1.0));
    y += line_height;
    
    // 6. MRS — Mesh Resonance Score
    let mrs = benchmark.avg_mrs();
    draw_text(&format!("MRS"), start_x, y, 14.0, Color::WHITE);
    draw_benchmark_bar(start_x + 50.0, y - 8.0, bar_width, bar_height, mrs, Color::new(0.0, 1.0, 0.8, 0.8));
    draw_text(&format!("{:.2}", mrs), start_x + 180.0, y, 12.0, Color::WHITE);
    y += line_height;
    
    // 7. SRL — Sisyphus Response Latency
    draw_text(&format!("SRL"), start_x, y, 14.0, Color::WHITE);
    if benchmark.last_srl_ms > 0 {
        draw_text(&format!("last: {}ms", benchmark.last_srl_ms), start_x + 50.0, y, 12.0, Color::new(0.2, 0.9, 0.2, 1.0));
    } else {
        draw_text(&format!("last: —"), start_x + 50.0, y, 12.0, Color::new(0.5, 0.5, 0.5, 0.7));
    }
}

fn draw_benchmark_bar(x: f32, y: f32, width: f32, height: f32, value: f32, color: Color) {
    // Background bar (dark)
    draw_rectangle(x, y, width, height, Color::new(0.2, 0.2, 0.2, 0.8));
    // Filled bar proportional to value
    let clamped = value.max(0.0).min(1.0);
    draw_rectangle(x, y, width * clamped, height, color);
    // Border
    draw_rectangle_lines(x, y, width, height, 1.0, Color::new(0.6, 0.6, 0.6, 0.6));
}
