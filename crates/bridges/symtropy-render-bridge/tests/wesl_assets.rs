// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use wesl::syntax::TranslationUnit;

const ND_SLICING: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/shaders/nd_slicing.wesl"
));
const HOLOGRAPHIC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/shaders/holographic.wesl"
));
const CRT_CONSCIOUSNESS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/shaders/crt_consciousness.wesl"
));
const TELEMETRY_TINT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/shaders/telemetry_tint.wesl"
));

fn assert_wesl_parses(name: &str, source: &str) {
    source
        .parse::<TranslationUnit>()
        .unwrap_or_else(|error| panic!("{name} is not valid WESL syntax: {error}"));
}

#[test]
fn runtime_nd_slicing_shader_is_present_and_parses() {
    assert_wesl_parses("nd_slicing.wesl", ND_SLICING);
}

#[test]
fn migrated_experimental_wesl_shaders_parse() {
    assert_wesl_parses("holographic.wesl", HOLOGRAPHIC);
    assert_wesl_parses("crt_consciousness.wesl", CRT_CONSCIOUSNESS);
}

#[test]
fn telemetry_tint_shader_is_present_and_parses() {
    assert_wesl_parses("telemetry_tint.wesl", TELEMETRY_TINT);
}
