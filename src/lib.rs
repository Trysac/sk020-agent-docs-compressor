//! Analyze and verify compression of SKILL.md, AGENTS.md and CLAUDE.md without losing instructions.
//!
//! The binary in `src/main.rs` is a thin CLI over these modules.
pub mod analyze;
pub mod diff;
pub mod md;
pub mod report;
pub mod split;
pub mod verify;
