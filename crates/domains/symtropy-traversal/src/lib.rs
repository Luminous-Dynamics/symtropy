// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Project Vector's headless traversal-domain foundation.
//!
//! This crate owns the stable traversal profile and the deterministic boundary
//! between recorded input and per-tick controller intent. It deliberately does
//! not depend on Bevy or a renderer. Physics integration is a separate layer:
//! a valid input frame is not evidence that a movement command was physically
//! feasible or that a replay reproduced successfully.

mod controller;
mod input;
mod manifest;
mod physics;
mod profile;

pub use controller::{
    TraversalCommand, TraversalController, TraversalControllerError, TraversalObservation,
};
pub use input::{AxisValue, TraversalInputCursor, TraversalInputError, TraversalInputFrame};
pub use manifest::{
    BuildIdentity, CheckpointReceipt, RunCategory, RunManifest, RunManifestError, RunStatus,
    VerifierIdentity, RUN_MANIFEST_SCHEMA_VERSION, world_snapshot_sha256,
};
pub use physics::{TraversalPhysicsError, apply_physics_command, observe_physics};
pub use profile::{
    StepPolicy, SubtickInputPolicy, TRAVERSAL_PROFILE_SCHEMA_VERSION, TraversalProfile,
    TraversalProfileError,
};
