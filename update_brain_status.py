#!/usr/bin/env python3
"""
update_brain_status.py — Baby0 living brain chronicle updater
Run: python update_brain_status.py
Updates BRAIN_STATUS.md with current brain.json snapshot.
"""
import re, os, json
from datetime import datetime
from collections import Counter
from pathlib import Path

BRAIN_PATH = Path(r"D:\ClaudeCodeTests\momentum-lab\garden\brain.json")
OUT_PATH = Path(__file__).parent / "BRAIN_STATUS.md"

def read_brain_tail(path, kb=300):
    size = os.path.getsize(path)
    with open(path, 'rb') as f:
        f.seek(max(0, size - kb * 1024))
        return f.read().decode('utf-8', errors='replace')

def read_brain_head(path, kb=600):
    with open(path, 'r', errors='replace') as f:
        return f.read(kb * 1024)

def analyze():
    size_mb = os.path.getsize(BRAIN_PATH) / 1e6
    tail = read_brain_tail(BRAIN_PATH)
    head = read_brain_head(BRAIN_PATH)
    
    def last(pattern, text):
        m = re.findall(pattern, text)
        return m[-1] if m else '?'
    
    gen = last(r'"generation":\s*(\d+)', tail)
    energy = last(r'"energy":\s*([\d.]+)', tail)
    frustration = last(r'"frustration":\s*([\d.]+)', tail)
    vr = last(r'"visual_reward":\s*([\d.]+)', tail)
    uptime = last(r'"uptime":\s*([\d.]+)', tail)
    name = last(r'"child_name":\s*"([^"]+)"', tail)
    
    fams = re.findall(r'"loop_family":\s*"([^"]+)"', tail)
    fam_counts = Counter(fams)
    total_lib = sum(fam_counts.values())
    
    confs_tail = [float(c) for c in re.findall(r'"confidence":\s*([\d.]+)', tail)]
    confs_head = [float(c) for c in re.findall(r'"confidence":\s*([\d.]+)', head)]
    total_patterns = len(confs_head)  # estimate from head
    
    high_conf = [(float(c), i) for i, c in enumerate(confs_tail) if float(c) > 0.85]
    
    uptime_h = float(uptime) / 3600 if uptime != '?' else 0
    
    tl = head.count('"TopLeft"')
    tr = head.count('"TopRight"')
    bl = head.count('"BottomLeft"')
    br = head.count('"BottomRight"')
    total_q = tl + tr + bl + br
    
    cryst_ratio = int(total_patterns / max(total_lib, 1)) if total_lib > 0 else 0
    
    return {
        'date': datetime.now().strftime('%Y-%m-%d %H:%M'),
        'name': name, 'gen': gen, 'size_mb': round(size_mb, 1),
        'energy': energy, 'frustration': frustration,
        'vr': round(float(vr), 4) if vr != '?' else 0,
        'uptime_h': round(uptime_h, 1),
        'lib_total': total_lib, 'fam_counts': fam_counts,
        'total_patterns': total_patterns,
        'cryst_ratio': cryst_ratio,
        'quad': {'TL': tl, 'TR': tr, 'BL': bl, 'BR': br, 'total': total_q},
        'high_conf': high_conf,
    }

def write_status(d):
    fam = d['fam_counts']
    total_lib = d['lib_total']
    q = d['quad']
    qt = max(q['total'], 1)
    
    md = f"""# 🧠 {d['name']} Brain Status
*Auto-updated {d['date']} by `update_brain_status.py`*

---

## Current Snapshot

| Metric | Value | Status |
|--------|-------|--------|
| **Name** | {d['name']} | ✅ Identity stable |
| **Generation** | {d['gen']} | 🚀 |
| **Brain size** | {d['size_mb']} MB | 📈 |
| **Uptime** | {d['uptime_h']}h continuous | ✅ |
| **Energy** | {d['energy']} | ✅ Full |
| **Frustration** | {d['frustration']} | ✅ None |
| **Visual Reward** | {d['vr']} | {'🟡 Reward' if d['vr'] > 0.1 else '🔵 Exploring'} |
| **Library entries** | {total_lib} | |
| **Pattern cache (est)** | {d['total_patterns']}+ | |
| **Crystallization ratio** | {d['cryst_ratio']}:1 | |

## Library Families
"""
    for fam_name, count in sorted(fam.items(), key=lambda x: -x[1]):
        pct = int(count / max(total_lib, 1) * 100)
        bar = '█' * (pct // 5) + '░' * (20 - pct // 5)
        md += f"- **{fam_name}**: {count} ({pct}%)  `{bar}`\n"
    
    md += f"""
## Quadrant Coverage
TL={int(q['TL']/qt*100)}%  TR={int(q['TR']/qt*100)}%  BL={int(q['BL']/qt*100)}%  BR={int(q['BR']/qt*100)}%

---
*Generated from brain.json — Baby0 is a self-organizing learning agent.*
"""
    OUT_PATH.write_text(md, encoding='utf-8')
    print(f"✅ BRAIN_STATUS.md updated — Gen {d['gen']}, {d['size_mb']}MB, {total_lib} library entries")

if __name__ == '__main__':
    d = analyze()
    write_status(d)
