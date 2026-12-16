// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Standalone test harness for the shared Symtropy protective-robotics
//! admission module. The implementation under test is the same source file
//! imported by symtropy-robotics-bridge-core; this crate adds no dependencies.

#[path = "../../../bridges/symtropy-robotics-bridge-core/src/actuation_admission.rs"]
mod actuation_admission;

pub use actuation_admission::*;
