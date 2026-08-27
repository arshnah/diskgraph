use crate::scan::Entry;

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub index: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub fn layout(entries: &[Entry], x: f64, y: f64, w: f64, h: f64) -> Vec<Rect> {
    let mut indexed: Vec<(usize, u64)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.size > 0)
        .map(|(i, e)| (i, e.size))
        .collect();

    if indexed.is_empty() || w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }

    indexed.sort_by_key(|b| std::cmp::Reverse(b.1));

    let total: u64 = indexed.iter().map(|(_, s)| s).sum();
    if total == 0 {
        return Vec::new();
    }

    let scale = (w * h) / total as f64;
    let sizes: Vec<f64> = indexed.iter().map(|(_, s)| *s as f64 * scale).collect();
    let indices: Vec<usize> = indexed.iter().map(|(i, _)| *i).collect();

    squarify(&indices, &sizes, x, y, w, h)
}

fn squarify(indices: &[usize], sizes: &[f64], x: f64, y: f64, w: f64, h: f64) -> Vec<Rect> {
    if sizes.is_empty() || w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }

    let side = w.min(h);
    let mut i = 1;
    while i < sizes.len() {
        if worst_ratio(&sizes[..i + 1], side) > worst_ratio(&sizes[..i], side) {
            break;
        }
        i += 1;
    }

    let mut rects = layout_row(&indices[..i], &sizes[..i], x, y, w, h);

    let row_sum: f64 = sizes[..i].iter().sum();
    let (nx, ny, nw, nh) = if w >= h {
        let row_width = row_sum / h;
        (x + row_width, y, w - row_width, h)
    } else {
        let row_height = row_sum / w;
        (x, y + row_height, w, h - row_height)
    };

    rects.extend(squarify(&indices[i..], &sizes[i..], nx, ny, nw, nh));
    rects
}

fn layout_row(indices: &[usize], sizes: &[f64], x: f64, y: f64, w: f64, h: f64) -> Vec<Rect> {
    let row_sum: f64 = sizes.iter().sum();
    let mut rects = Vec::with_capacity(sizes.len());

    if w >= h {
        let row_width = row_sum / h;
        let mut cy = y;
        for (k, s) in sizes.iter().enumerate() {
            let rh = s / row_width;
            rects.push(Rect {
                index: indices[k],
                x,
                y: cy,
                w: row_width,
                h: rh,
            });
            cy += rh;
        }
    } else {
        let row_height = row_sum / w;
        let mut cx = x;
        for (k, s) in sizes.iter().enumerate() {
            let rw = s / row_height;
            rects.push(Rect {
                index: indices[k],
                x: cx,
                y,
                w: rw,
                h: row_height,
            });
            cx += rw;
        }
    }

    rects
}

fn worst_ratio(sizes: &[f64], side: f64) -> f64 {
    if sizes.is_empty() {
        return f64::INFINITY;
    }
    let total: f64 = sizes.iter().sum();
    let max = sizes.iter().cloned().fold(f64::MIN, f64::max);
    let min = sizes.iter().cloned().fold(f64::MAX, f64::min);
    if total == 0.0 || min == 0.0 {
        return f64::INFINITY;
    }
    let side2 = side * side;
    let total2 = total * total;
    (side2 * max / total2).max(total2 / (side2 * min))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::Entry;
    use std::path::PathBuf;

    fn entry(name: &str, size: u64) -> Entry {
        Entry {
            name: name.to_string(),
            path: PathBuf::from(name),
            is_dir: false,
            size,
            children: Vec::new(),
        }
    }

    #[test]
    fn areas_are_proportional_to_size() {
        let entries = vec![entry("a", 100), entry("b", 100)];
        let rects = layout(&entries, 0.0, 0.0, 20.0, 10.0);
        assert_eq!(rects.len(), 2);
        let total_area: f64 = rects.iter().map(|r| r.w * r.h).sum();
        assert!((total_area - 200.0).abs() < 0.01, "got {}", total_area);
        for r in &rects {
            let area = r.w * r.h;
            assert!(
                (area - 100.0).abs() < 0.01,
                "expected equal split, got {}",
                area
            );
        }
    }

    #[test]
    fn zero_size_entries_are_skipped() {
        let entries = vec![entry("a", 100), entry("empty", 0)];
        let rects = layout(&entries, 0.0, 0.0, 20.0, 10.0);
        assert_eq!(rects.len(), 1);
        assert_eq!(rects[0].index, 0);
    }

    #[test]
    fn all_zero_size_produces_no_rects() {
        let entries = vec![entry("a", 0), entry("b", 0)];
        let rects = layout(&entries, 0.0, 0.0, 20.0, 10.0);
        assert!(rects.is_empty());
    }

    #[test]
    fn empty_input_does_not_panic() {
        let rects = layout(&[], 0.0, 0.0, 20.0, 10.0);
        assert!(rects.is_empty());
    }

    #[test]
    fn rects_stay_within_bounds() {
        let entries = vec![
            entry("a", 500),
            entry("b", 300),
            entry("c", 100),
            entry("d", 50),
            entry("e", 10),
        ];
        let rects = layout(&entries, 0.0, 0.0, 30.0, 15.0);
        for r in &rects {
            assert!(r.x >= 0.0 && r.y >= 0.0);
            assert!(r.x + r.w <= 30.0 + 0.01);
            assert!(r.y + r.h <= 15.0 + 0.01);
        }
    }
}
