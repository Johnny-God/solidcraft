//! A `solid_simplify` feature: Simplify Solid merges edge-adjacent faces that lie on one surface
//! of a solid body, with the picked `faces` and `body` saved with it. Additive: an older design
//! simply has no such feature, so no older design is rewritten. A design that has one opens with
//! a warning in the last release and keeps what it can't read (`crates/doc/src/newer_file.rs`).
