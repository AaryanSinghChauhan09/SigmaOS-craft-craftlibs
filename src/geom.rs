//! 2D geometry primitives for craft applications.
//!
//! [`Point`], [`Rect`], [`Transform2`] (affine: translate/scale/rotate/
//! mirror about origin), and cubic [`bezier_eval`] with arc-length
//! approximation used for path stroking and hit-testing.

use serde::{Deserialize, Serialize};

/// A 2D point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance_to(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }

    /// Apply a transform.
    pub fn transform(&self, t: &Transform2) -> Point {
        t.apply(*self)
    }
}

/// An axis-aligned rectangle (x/y = top-left, w/h >= 0 normalized on build).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x,
            y,
            w: w.abs(),
            h: h.abs(),
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    /// Whether `p` lies inside (edges inclusive).
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }

    /// Intersection area with another rect (0.0 when disjoint).
    pub fn intersection_area(&self, other: &Rect) -> f64 {
        let w = (self.right().min(other.right()) - self.x.max(other.x)).max(0.0);
        let h = (self.bottom().min(other.bottom()) - self.y.max(other.y)).max(0.0);
        w * h
    }

    /// Union bounding box.
    pub fn union(&self, other: &Rect) -> Rect {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        Rect::new(
            x1,
            y1,
            self.right().max(other.right()) - x1,
            self.bottom().max(other.bottom()) - y1,
        )
    }
}

/// Affine 2D transform: `x' = a*x + c*y + tx`, `y' = b*x + d*y + ty`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform2 {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Transform2 {
    pub const IDENTITY: Transform2 = Transform2 {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    pub fn translation(tx: f64, ty: f64) -> Self {
        Self {
            tx,
            ty,
            ..Self::IDENTITY
        }
    }

    /// Uniform scale.
    pub fn scale(s: f64) -> Self {
        Self {
            a: s,
            d: s,
            ..Self::IDENTITY
        }
    }

    /// Rotation by `rad` radians about the origin.
    pub fn rotation(rad: f64) -> Self {
        let (sn, cs) = rad.sin_cos();
        Self {
            a: cs,
            b: sn,
            c: -sn,
            d: cs,
            ..Self::IDENTITY
        }
    }

    /// Horizontal/vertical mirror (sx/sy = ±1).
    pub fn mirror(sx: f64, sy: f64) -> Self {
        Self {
            a: sx,
            d: sy,
            ..Self::IDENTITY
        }
    }

    /// Compose: `self` applied AFTER `other` (`self * other`).
    pub fn then(&self, other: &Transform2) -> Transform2 {
        Transform2 {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            tx: self.a * other.tx + self.c * other.ty + self.tx,
            ty: self.b * other.tx + self.d * other.ty + self.ty,
        }
    }

    pub fn apply(&self, p: Point) -> Point {
        Point {
            x: self.a * p.x + self.c * p.y + self.tx,
            y: self.b * p.x + self.d * p.y + self.ty,
        }
    }

    /// Determinant (signed area scale factor; negative = mirrored).
    pub fn determinant(&self) -> f64 {
        self.a * self.d - self.b * self.c
    }

    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }
}

/// Evaluate a cubic Bézier at parameter `t` (clamped 0..=1).
/// `p0`/`p3` are endpoints, `p1`/`p2` control points.
pub fn bezier_eval(p0: Point, p1: Point, p2: Point, p3: Point, t: f64) -> Point {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Point {
        x: b0 * p0.x + b1 * p1.x + b2 * p2.x + b3 * p3.x,
        y: b0 * p0.y + b1 * p1.y + b2 * p2.y + b3 * p3.y,
    }
}

/// Approximate arc length of a cubic Bézier by uniform sampling.
pub fn bezier_length(p0: Point, p1: Point, p2: Point, p3: Point, samples: usize) -> f64 {
    let samples = samples.max(2);
    let mut prev = bezier_eval(p0, p1, p2, p3, 0.0);
    let mut len = 0.0;
    for i in 1..=samples {
        let cur = bezier_eval(p0, p1, p2, p3, i as f64 / samples as f64);
        len += prev.distance_to(&cur);
        prev = cur;
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_distance_aaa() {
        // Arrange + Act + Assert
        assert_eq!(Point::new(0.0, 0.0).distance_to(&Point::new(3.0, 4.0)), 5.0);
    }

    #[test]
    fn rect_contains_and_union_aaa() {
        // Arrange
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        // Act + Assert
        assert!(r.contains(Point::new(5.0, 5.0)));
        assert!(!r.contains(Point::new(11.0, 5.0)));
        let u = r.union(&Rect::new(5.0, 5.0, 10.0, 10.0));
        assert_eq!((u.w, u.h), (15.0, 15.0));
        assert_eq!(r.intersection_area(&Rect::new(5.0, 0.0, 10.0, 10.0)), 50.0);
    }

    #[test]
    fn transform_translate_rotate_aaa() {
        // Arrange
        let t = Transform2::translation(10.0, 0.0)
            .then(&Transform2::rotation(std::f64::consts::FRAC_PI_2));
        // Act — rotate (1,0) by 90° then translate
        let p = t.apply(Point::new(1.0, 0.0));
        // Assert
        assert!((p.x - 10.0).abs() < 1e-9);
        assert!((p.y - 1.0).abs() < 1e-9);
    }

    #[test]
    fn transform_determinant_sign_aaa() {
        // Arrange + Act + Assert
        assert!(Transform2::scale(2.0).determinant() > 0.0);
        assert!(Transform2::mirror(-1.0, 1.0).determinant() < 0.0);
    }

    #[test]
    fn bezier_endpoints_and_midpoint_aaa() {
        // Arrange
        let (p0, p1, p2, p3) = (
            Point::new(0.0, 0.0),
            Point::new(0.0, 1.0),
            Point::new(1.0, 1.0),
            Point::new(1.0, 0.0),
        );
        // Act + Assert
        assert_eq!(bezier_eval(p0, p1, p2, p3, 0.0), p0);
        assert_eq!(bezier_eval(p0, p1, p2, p3, 1.0), p3);
        let mid = bezier_eval(p0, p1, p2, p3, 0.5);
        assert!((mid.x - 0.5).abs() < 1e-9);
        assert!(mid.y > 0.7); // curve bulges upward
    }

    #[test]
    fn bezier_length_positive_and_ordered_aaa() {
        // Arrange
        let (p0, p1, p2, p3) = (
            Point::new(0.0, 0.0),
            Point::new(0.0, 1.0),
            Point::new(1.0, 1.0),
            Point::new(1.0, 0.0),
        );
        // Act
        let len = bezier_length(p0, p1, p2, p3, 64);
        // Assert — curve longer than the chord (1.0)
        assert!(len > 1.0 && len < 3.0);
    }
}
