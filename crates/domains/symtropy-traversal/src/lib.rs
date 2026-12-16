// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Project Vector's headless traversal-domain foundation.
//!
//! This crate owns the stable traversal profile and the deterministic boundary
//! between recorded input and per-tick controller intent. It deliberately does
//! not depend on Bevy or a renderer. Physics integration is a separate layer:
//! a valid input frame is not evidence that a movement command was physically
//! feasible or that a replay reproduced successfully.

mod input;
mod profile;

pub use input::{
    AxisValue, TraversalInputCursor, TraversalInputError, TraversalInputFrame,
};
pub use profile::{
    StepPolicy, SubtickInputPolicy, TraversalProfile, TraversalProfileError,
    TRAVERSAL_PROFILE_SCHEMA_VERSION,
};
