//! Dinoshark per MSX2++ con il V9968, in Rust (ADR 0076).

#![cfg_attr(target_arch = "z80", no_std, feature(asm_experimental_arch))]

#[cfg(target_arch = "z80")]
extern crate alloc;

pub mod gait;
pub mod heap;
pub mod ring;
pub mod sound;
pub mod view;

#[cfg(target_arch = "z80")]
mod msx;
