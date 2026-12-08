//! SigmaOS craft-libs — shared asset library, color math, and geometry
//! utilities for the SigmaOS Craft suite.
//!
//! Three cooperating domains:
//! - [`asset`]: content-addressed asset library (register, resolve,
//!   dedupe by content hash, kind/tag indexing).
//! - [`color`]: sRGB color model with hex parsing/formatting, HSL
//!   conversion, linear-light mixing, relative luminance (WCAG).
//! - [`geom`]: 2D primitives — points, rectangles, affine transforms,
//!   cubic Bézier evaluation and arc-length approximation.

#![forbid(unsafe_code)]

pub mod asset;
pub mod color;
pub mod geom;

pub use asset::{Asset, AssetKind, AssetLibrary};
pub use color::{Color, Hsl};
pub use geom::{Point, Rect, Transform2};
