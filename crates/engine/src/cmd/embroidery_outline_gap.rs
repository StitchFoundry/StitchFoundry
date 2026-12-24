//! Check Design's gap-in-outline test: a fill whose outline (a run or satin sewn round it) sits
//! away from its edge, so the fabric shows between them.

use sf_core::geom::{BBox, Contour, Point, Shape, polyline, shape::FLATTEN_TOLERANCE};
use sf_core::model::{Design, ObjectKind};

/// A gap narrower than this (mm) is hidden by the outline's own thread width.
pub const GAP_MIN: f64 = 0.4;
/// An outline farther than this (mm) from the fill isn't taken to be that fill's outline.
pub const MATCH_MAX: f64 = 2.5;
/// Share of the outline that must lie outside the fill to count as a gap (not an overlap).
const OUTSIDE_SHARE: f64 = 0.8;

/// One gap: the fill and outline object indexes, the gap (mm: how far the outline's nearest point
/// sits from the fill's edge) and a point on the outline.
pub struct OutlineGap {
    pub fill: usize,
    pub outline: usize,
    pub gap: f64,
    pub at: Point,
}

/// Points along a polyline: its vertices and the middle of each segment.
fn samples(pts: &[Point], closed: bool) -> Vec<Point> {
    let mut out = pts.to_vec();
    let n = pts.len();
    let last = if closed { n } else { n.saturating_sub(1) };
    for i in 0..last {
        if let (Some(a), Some(b)) = (pts.get(i), pts.get((i + 1) % n.max(1))) {
            out.push(a.midpoint(*b));
        }
    }
    out
}

/// A fill's edge, flattened once: its rings (outer outline and holes) for distances, its polygon
/// for inside tests (as [`Shape::contains`] flattens it) and the box its outline can lie in.
struct Edge {
    rings: Vec<Vec<Point>>,
    polygon: sf_core::geom::Polygon,
    reach: BBox,
}

impl Edge {
    fn of(shape: &Shape) -> Edge {
        let outer = shape.outer.polyline(FLATTEN_TOLERANCE);
        // every point of a matching outline is within MATCH_MAX of the edge, so inside this box
        let reach = BBox::from_points(outer.iter().copied()).expanded(MATCH_MAX);
        let mut rings = vec![outer];
        rings.extend(shape.holes.iter().map(|h| h.polyline(FLATTEN_TOLERANCE)));
        Edge { rings, polygon: shape.polygon(FLATTEN_TOLERANCE * 4.0), reach }
    }

    /// Distance from `p` to the edge, and whether it's outside.
    fn distance(&self, p: Point) -> (f64, bool) {
        let d = self.rings.iter().map(|r| polyline::distance_to_ring(r, p)).fold(f64::INFINITY, f64::min);
        (d, !self.polygon.contains(p))
    }
}

/// An outline's sample points and their box.
struct Samples {
    pts: Vec<Point>,
    bbox: BBox,
}

impl Samples {
    fn of(c: &Contour) -> Samples {
        let pts = samples(&c.polyline(FLATTEN_TOLERANCE), c.closed);
        Samples { bbox: BBox::from_points(pts.iter().copied()), pts }
    }
}

/// The gap of `s` from `edge`, when it traces it from outside: the nearest approach, so an
/// outline 1 mm out reads 1.0 whatever its corners do.
fn gap_of(edge: &Edge, s: &Samples) -> Option<(f64, Point)> {
    // an outline reaching farther than MATCH_MAX from the fill isn't its outline: most pairs in a
    // big design end here, without measuring anything
    let first = *s.pts.first()?;
    if !edge.reach.contains_box(&s.bbox) {
        return None;
    }
    let (mut outside, mut near) = (0usize, (f64::INFINITY, first));
    for p in &s.pts {
        let (d, out) = edge.distance(*p);
        if !d.is_finite() || d > MATCH_MAX {
            return None;
        }
        if out {
            outside += 1;
            if d < near.0 {
                near = (d, *p);
            }
        }
    }
    let share = outside as f64 / s.pts.len() as f64;
    (outside > 0 && share >= OUTSIDE_SHARE && near.0 >= GAP_MIN).then_some(near)
}

/// What an object offers as an outline: a closed run's samples, or a satin's two rails'.
enum Outline {
    Run(Samples),
    Satin(Samples, Samples),
}

/// Every fill whose outline sits `GAP_MIN` mm or more outside its edge.
pub fn outline_gaps(design: &Design) -> Vec<OutlineGap> {
    let outlines: Vec<(usize, Outline)> = design
        .objects
        .iter()
        .enumerate()
        .filter_map(|(j, o)| match &o.kind {
            ObjectKind::Run(r) if r.path.closed => Some((j, Outline::Run(Samples::of(&r.path)))),
            ObjectKind::Satin(s) => Some((j, Outline::Satin(Samples::of(&s.column.rail_a()), Samples::of(&s.column.rail_b())))),
            _ => None,
        })
        .collect();
    let mut found = Vec::new();
    for (i, fill) in design.objects.iter().enumerate() {
        let ObjectKind::Fill(f) = &fill.kind else { continue };
        let edge = Edge::of(&f.shape);
        for (j, outline) in &outlines {
            let best = match outline {
                Outline::Run(s) => gap_of(&edge, s),
                // a satin border centred on the edge has a rail inside the fill: only a column
                // lying wholly outside leaves a gap, as wide as its nearer rail is far
                Outline::Satin(a, b) => match (gap_of(&edge, a), gap_of(&edge, b)) {
                    (Some(x), Some(y)) => Some(if x.0 <= y.0 { x } else { y }),
                    _ => None,
                },
            };
            if let Some((gap, at)) = best {
                found.push(OutlineGap { fill: i, outline: *j, gap, at });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use sf_core::model::{FillObject, RunObject};

    /// `n` round fills on a grid, each with a closed run 1 mm outside it.
    fn grid(n: usize) -> Design {
        let mut d = Design::default();
        for k in 0..n {
            let c = Point::new((k % 40) as f64 * 12.0 + 5.0, (k / 40) as f64 * 12.0 + 5.0);
            d.add(ObjectKind::Fill(FillObject::new(Shape::ellipse(c, 4.0, 4.0), Default::default())), 0);
            let ring = Shape::ellipse(c, 5.0, 5.0).outer;
            d.add(ObjectKind::Run(RunObject { path: ring, params: Default::default() }), 0);
        }
        d
    }

    #[test]
    fn each_fill_finds_its_own_outline_only() {
        let gaps = outline_gaps(&grid(60));
        assert_eq!(gaps.len(), 60);
        for g in &gaps {
            assert_eq!(g.outline, g.fill + 1, "a fill matched another fill's outline");
            assert!((g.gap - 1.0).abs() < 0.05, "{}", g.gap);
        }
    }

    /// Issue 342: every fill was measured against every outline, flattening both each time, so a
    /// few hundred objects took seconds; outlines out of a fill's reach are now skipped unmeasured.
    #[test]
    fn many_objects_check_quickly() {
        let d = grid(1500);
        let t = std::time::Instant::now();
        let gaps = outline_gaps(&d);
        assert_eq!(gaps.len(), 1500);
        assert!(t.elapsed() < std::time::Duration::from_secs(2), "{:?} for 3000 objects", t.elapsed());
    }
}
