use mountainheart_terrain_intervention::{analyze, DesignPlane, TerrainGrid};

fn main() {
    let cases = [
        ("flat_zero", vec![10.0; 4], DesignPlane::horizontal(10.0)),
        ("constant_fill_2m", vec![0.0; 4], DesignPlane::horizontal(2.0)),
        ("constant_cut_3m", vec![5.0; 4], DesignPlane::horizontal(2.0)),
        ("mixed_sign", vec![1.0, -1.0, -1.0, -1.0], DesignPlane::horizontal(0.0)),
    ];

    println!("{{");
    println!("  \"benchmark\": \"mountainheart-terrain-intervention-reference-v0.1\",");
    println!("  \"model\": \"regular-grid-p1-triangulation-fixed-p00-p11-diagonal\",");
    println!("  \"units\": {{\"length\": \"m\", \"area\": \"m2\", \"volume\": \"m3\"}},");
    println!("  \"cases\": [");
    for (index, (name, elevations, design)) in cases.iter().enumerate() {
        let grid = TerrainGrid { nx: 2, ny: 2, dx_m: 1.0, dy_m: 1.0, elevations_m: elevations.clone() };
        let result = analyze(&grid, *design).expect("built-in analytical fixture must be valid");
        println!(
            "    {{\"id\":\"{}\",\"cut_m3\":{:.12},\"fill_m3\":{:.12},\"net_cut_minus_fill_m3\":{:.12},\"signed_reference_m3\":{:.12},\"conservation_residual_m3\":{:.12}}}{}",
            name,
            result.cut_volume_m3,
            result.fill_volume_m3,
            result.net_cut_minus_fill_m3,
            result.signed_reference_volume_m3,
            result.conservation_residual_m3,
            if index + 1 == cases.len() { "" } else { "," }
        );
    }
    println!("  ]");
    println!("}}");
}
