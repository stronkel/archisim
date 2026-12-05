//! The 2D library (Biblioteca 2D): plan drawings by AD5 — furniture,
//! sanitary ware, kitchens, tableware, people, pets, plants and vehicles,
//! 888 drawings in twenty rooms — brought from sheets of drawings by
//! `scripts/biblioteca_2d.py` (`docs/BIBLIOTECA_2D.md`).
//!
//! Each drawing is real-sized, in metres, centred on its box, with white
//! outlines (masks) under its lines and two pens (outline and detail).
//! They are turned here to face the way the object families do: what
//! stands against a wall has it at the lowest `y`, chairs and armchairs
//! their back, people look towards `+y`.
//!
//! Each drawing also says where it stretches ([`Shape::stretch_x`],
//! [`Shape::stretch_y`]): a band across the middle with the fewest lines
//! crossing it, so a longer sofa keeps its arms and a wider bed its
//! pillows.
//!
//! No dependencies and no knowledge of the model: `archisim-core` makes
//! plan symbols of them, `archisim-library` object types.

const DATA: &str = include_str!("../data/biblioteca_2d.txt");

/// Where a drawing goes in the drawing order: furniture under the things
/// of daily life, these under people and pets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    Furniture,
    Objects,
    People,
}

/// A drawn line: outline pen or detail pen, closed or open, its points.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub outline: bool,
    pub closed: bool,
    pub points: Vec<[f64; 2]>,
}

/// One drawing of the library, turned to face as the families do.
#[derive(Debug, Clone)]
pub struct Drawing {
    /// Its code: sheet and number (`3C-07`, `5A-01`, conjuntos `3C-C2`).
    pub id: &'static str,
    /// Its name as written on the sheet (several drawings may share it).
    pub name: &'static str,
    /// The room it belongs to (`Comedor`, `Personas`…).
    pub room: &'static str,
    pub layer: Layer,
    /// It stands against a wall (at the lowest `y`).
    pub wall: bool,
    /// Size in plan (along `x` and `y`) and height of its box, metres.
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    masks: Vec<Vec<[f64; 2]>>,
    lines: Vec<Line>,
}

/// A drawing turned a number of quarter turns: what a plan symbol is
/// made of.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub width: f64,
    pub depth: f64,
    pub masks: Vec<Vec<[f64; 2]>>,
    pub lines: Vec<Line>,
    /// The band along `x` that stretches (from, to; centred coordinates).
    pub stretch_x: [f64; 2],
    /// The band along `y` that stretches.
    pub stretch_y: [f64; 2],
}

/// Quarter turns (counter-clockwise) that bring a drawing to face as the
/// families do: the back of a chair or armchair at the lowest `y`, people
/// looking towards `+y`. Drawings against a wall come with it already
/// there (the script turns them).
const FRONT_TURNS: &[(&str, u8)] = &[
    ("3B-01", 2),
    ("3B-02", 2),
    ("3B-03", 2),
    ("3B-04", 2),
    ("3B-05", 2),
    ("3B-06", 2),
    ("1F-01", 2),
    ("1F-02", 2),
    ("1F-03", 2),
    ("1F-05", 2),
    ("2A-03", 1),
    ("2A-05", 1),
    ("9A-03", 1),
    ("9A-05", 3),
    ("7A-01", 2),
    ("7A-02", 2),
    ("7A-03", 2),
    ("7A-04", 2),
    ("7B-01", 2),
    ("7B-02", 2),
    ("7B-03", 2),
    ("7B-04", 2),
    ("7B-05", 2),
    ("7C-01", 2),
    ("7C-02", 2),
    ("7C-03", 2),
    ("7C-04", 2),
];

/// Every drawing of the library, in the order of the sheets.
pub fn drawings() -> &'static [Drawing] {
    static ALL: std::sync::OnceLock<Vec<Drawing>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| parse(DATA))
}

/// A drawing by its code.
pub fn by_id(id: &str) -> Option<&'static Drawing> {
    drawings().iter().find(|d| d.id == id)
}

/// A point list `x,y;dx,dy;…` in tenths of a millimetre, as metres.
fn points(text: &str) -> Vec<[f64; 2]> {
    let (mut x, mut y) = (0i64, 0i64);
    let mut out = Vec::new();
    for (i, pair) in text.split(';').enumerate() {
        let Some((a, b)) = pair.split_once(',') else {
            continue;
        };
        let (Ok(a), Ok(b)) = (a.trim().parse::<i64>(), b.trim().parse::<i64>()) else {
            continue;
        };
        if i == 0 {
            (x, y) = (a, b);
        } else {
            x += a;
            y += b;
        }
        out.push([x as f64 / 10_000.0, y as f64 / 10_000.0]);
    }
    out
}

/// A point turned `q` quarter turns counter-clockwise.
fn turn(p: [f64; 2], q: u8) -> [f64; 2] {
    match q % 4 {
        0 => p,
        1 => [-p[1], p[0]],
        2 => [-p[0], -p[1]],
        _ => [p[1], -p[0]],
    }
}

fn parse(data: &'static str) -> Vec<Drawing> {
    let mut out: Vec<Drawing> = Vec::new();
    let finish = |d: &mut Drawing| {
        let q = FRONT_TURNS.iter().find(|e| e.0 == d.id).map_or(0, |e| e.1);
        if q != 0 {
            for m in &mut d.masks {
                for p in m.iter_mut() {
                    *p = turn(*p, q);
                }
            }
            for l in &mut d.lines {
                for p in l.points.iter_mut() {
                    *p = turn(*p, q);
                }
            }
            if q % 2 == 1 {
                std::mem::swap(&mut d.width, &mut d.depth);
            }
        }
    };
    for line in data.lines() {
        let mut f = line.split('|');
        match f.next() {
            Some("S") => {
                let v: Vec<&'static str> = f.collect();
                if v.len() < 8 {
                    continue;
                }
                if let Some(last) = out.last_mut() {
                    finish(last);
                }
                let num = |s: &str| s.parse::<f64>().unwrap_or(0.5);
                out.push(Drawing {
                    id: v[0],
                    name: v[1],
                    room: v[2],
                    layer: match v[3] {
                        "personas" => Layer::People,
                        "objetos" => Layer::Objects,
                        _ => Layer::Furniture,
                    },
                    wall: v[4] == "1",
                    width: num(v[5]),
                    depth: num(v[6]),
                    height: num(v[7]),
                    masks: Vec::new(),
                    lines: Vec::new(),
                });
            }
            Some("M") => {
                if let (Some(s), Some(p)) = (out.last_mut(), f.next()) {
                    s.masks.push(points(p));
                }
            }
            Some(k @ ("C" | "D")) => {
                let closed = f.next() == Some("1");
                if let (Some(s), Some(p)) = (out.last_mut(), f.next()) {
                    s.lines.push(Line {
                        outline: k == "C",
                        closed,
                        points: points(p),
                    });
                }
            }
            _ => {}
        }
    }
    if let Some(last) = out.last_mut() {
        finish(last);
    }
    out
}

impl Drawing {
    /// It is a vehicle.
    pub fn is_vehicle(&self) -> bool {
        self.room == "Vehículos"
    }

    /// Its white outlines, as it faces.
    pub fn masks(&self) -> &[Vec<[f64; 2]>] {
        &self.masks
    }

    /// Its lines, as it faces.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// The drawing turned `q` more quarter turns counter-clockwise, with
    /// the bands where it stretches.
    pub fn shape(&self, q: u8) -> Shape {
        let masks: Vec<Vec<[f64; 2]>> = self
            .masks
            .iter()
            .map(|m| m.iter().map(|p| turn(*p, q)).collect())
            .collect();
        let lines: Vec<Line> = self
            .lines
            .iter()
            .map(|l| Line {
                points: l.points.iter().map(|p| turn(*p, q)).collect(),
                ..l.clone()
            })
            .collect();
        let (width, depth) = if q % 2 == 1 {
            (self.depth, self.width)
        } else {
            (self.width, self.depth)
        };
        let stretch_x = stretch_band(&lines, 0, width);
        let stretch_y = stretch_band(&lines, 1, depth);
        Shape {
            width,
            depth,
            masks,
            lines,
            stretch_x,
            stretch_y,
        }
    }
}

/// The band along one axis (0: `x`, 1: `y`) that a drawing of that size
/// stretches by: its two ends, each between a fifth and nearly a half
/// from its side, where the fewest lines cross (the gaps between a sofa's
/// arms and its seat, between a bed's pillows and its quilt); among
/// equals, the one nearest a third from the side.
pub fn stretch_band(lines: &[Line], axis: usize, size: f64) -> [f64; 2] {
    let half = size / 2.0;
    let mut los = Vec::new();
    let mut his = Vec::new();
    for l in lines {
        let n = l.points.len();
        let pairs = if l.closed { n } else { n.saturating_sub(1) };
        for i in 0..pairs {
            let a = l.points[i][axis];
            let b = l.points[(i + 1) % n][axis];
            let (lo, hi) = if a < b { (a, b) } else { (b, a) };
            if hi - lo > 1e-6 {
                los.push(lo);
                his.push(hi);
            }
        }
    }
    los.sort_by(f64::total_cmp);
    his.sort_by(f64::total_cmp);
    // Segments that cross `c`: started before it and not ended by it.
    let crossing = |c: f64| {
        let started = los.partition_point(|x| *x < c);
        let ended = his.partition_point(|x| *x <= c);
        started - ended
    };
    let best = |from: f64, to: f64, aim: f64| {
        let mut out = (usize::MAX, f64::MAX, aim);
        let steps = 50;
        for i in 0..=steps {
            let t = from + (to - from) * i as f64 / steps as f64;
            let c = -half + t * size;
            let key = (crossing(c), (t - aim).abs());
            if key.0 < out.0 || (key.0 == out.0 && key.1 < out.1) {
                out = (key.0, key.1, c);
            }
        }
        out.2
    };
    let a = best(0.2, 0.45, 1.0 / 3.0);
    let b = best(0.55, 0.8, 2.0 / 3.0);
    [a, b]
}

/// Where a coordinate along one axis goes when a drawing of `size` is
/// drawn `new` long, stretching between `band`: what lies before the band
/// moves with its side, what lies after it with the other, the band takes
/// the rest. When the band would shrink to less than a fifth of itself,
/// the whole drawing is scaled instead.
pub fn stretch(v: f64, size: f64, new: f64, band: [f64; 2]) -> f64 {
    let half = size / 2.0;
    let before = (band[0] + half).max(0.0);
    let after = (half - band[1]).max(0.0);
    let middle = (band[1] - band[0]).max(0.0);
    let new_middle = new - before - after;
    if size <= 1e-9 {
        return v;
    }
    if middle <= 1e-9 || new_middle < 0.2 * middle {
        return v * new / size;
    }
    let nhalf = new / 2.0;
    if v <= band[0] {
        v + half - nhalf
    } else if v >= band[1] {
        v - half + nhalf
    } else {
        -nhalf + before + (v - band[0]) * new_middle / middle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_reads_whole_and_faces() {
        let all = drawings();
        assert_eq!(all.len(), 888);
        for d in all {
            assert!(!d.masks.is_empty() && !d.lines.is_empty(), "{}", d.id);
            let xs = d.lines.iter().flat_map(|l| l.points.iter().map(|p| p[0]));
            let (lo, hi) = xs.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            // Within 5 cm, or 1,5 % of the big ones (trees: the mask is a
            // little wider than the lines).
            let tol = (d.width * 0.015).max(0.05);
            assert!((lo + hi).abs() < tol, "{} centred", d.id);
            assert!(
                ((hi - lo) - d.width).abs() < tol,
                "{} as wide as it says",
                d.id
            );
        }
        // An armchair drawn with its back to the left now has it below.
        let chair = by_id("2A-03").unwrap();
        assert!((chair.width - 0.842).abs() < 0.01, "{chair:?}");
    }

    #[test]
    fn a_sofa_keeps_its_arms() {
        let sofa = by_id("2A-02").unwrap().shape(0);
        let [a, b] = sofa.stretch_x;
        assert!(a < -0.2 && b > 0.2, "{a} {b}");
        // Three metres long: the ends move, the arms stay as wide.
        let w = sofa.width;
        let arm = stretch(-w / 2.0 + 0.1, w, 3.0, sofa.stretch_x);
        assert!((arm - (-1.5 + 0.1)).abs() < 1e-9);
        let middle = stretch(0.0, w, 3.0, sofa.stretch_x);
        assert!(middle.abs() < 0.2, "{middle}");
        // Much shorter: scaled.
        assert!((stretch(w / 2.0, w, 0.5, sofa.stretch_x) - 0.25).abs() < 1e-9);
    }

    #[test]
    fn turned_drawings_swap_their_sides() {
        let bed = by_id("5A-01").unwrap();
        let s = bed.shape(1);
        assert_eq!((s.width, s.depth), (bed.depth, bed.width));
    }
}
