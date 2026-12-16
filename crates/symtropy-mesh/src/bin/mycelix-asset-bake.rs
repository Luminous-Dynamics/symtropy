// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Initial physics-aware mesh payload baker.
//!
//! This prototype emits one preview cluster. It does not yet partition meshlets,
//! generate LODs, perform virtualized geometry, or certify self-intersection-free
//! solids. Mass properties are emitted only for a single closed shell with a
//! caller-supplied uniform density.

use std::env;
use std::fs::File;
use std::io::{self, Write};

use serde::Deserialize;
use symtropy_mesh::meshlet_physics::{MultiPhysicsMeshletMesh, MultiPhysicsVertex};

#[derive(Debug, Deserialize)]
struct MeshInput {
    vertices: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    /// Required: no guessed/default density is permitted for mass properties.
    mass_density: f64,
    elastic_modulus: f32,
    thermal_conductivity: f32,
    acoustic_impedance: f32,
    /// JSON integers are parsed wide, then checked before conversion.
    indices: Vec<u64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: mycelix-asset-bake <input_json|gen-mock-octahedron> <output_mpvg_path>");
        eprintln!("Input JSON requires vertices, normals, uvs, u32-compatible triangle indices,");
        eprintln!("mass_density, elastic_modulus, thermal_conductivity and acoustic_impedance.");
        std::process::exit(2);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    let (vertices, indices) = if input_path == "gen-mock-octahedron" {
        generate_mock_octahedron()
    } else {
        parse_json_geometry(input_path)?
    };

    let density = uniform_density(&vertices)?;
    let mesh = MultiPhysicsMeshletMesh::try_build(vertices, indices)?
        .with_uniform_density_mass_properties(density)?;

    let cooked_bytes = mesh.cook_binary()?;
    let mut out_file = File::create(output_path)?;
    out_file.write_all(&cooked_bytes)?;

    println!("Bake completed: geometry payload serialized.");
    println!("Output: {output_path}");
    println!("Cooked bytes: {}", cooked_bytes.len());
    println!("Preview clusters: {} (single-cluster prototype)", mesh.meshlets.len());

    if let Some(properties) = &mesh.mass_properties {
        println!("Volume: {:.12} m^3", properties.volume_m3);
        println!("Mass: {:.12} kg", properties.mass_kg);
        println!("Center of mass: {:?}", properties.center_of_mass_m);
        println!(
            "Central inertia tensor (kg*m^2): {:?}",
            properties.inertia_tensor_com_kg_m2
        );
        println!(
            "Self-intersection check: {} (separate qualification still required)",
            properties.self_intersection_check
        );
    }

    Ok(())
}

fn parse_json_geometry(
    path: &str,
) -> Result<(Vec<MultiPhysicsVertex>, Vec<u32>), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);
    let input: MeshInput = serde_json::from_reader(reader)?;

    if input.vertices.is_empty()
        || input.normals.len() != input.vertices.len()
        || input.uvs.len() != input.vertices.len()
    {
        return Err(
            "vertices, normals and uvs must be non-empty arrays of equal length".into(),
        );
    }
    if !input.mass_density.is_finite() || input.mass_density <= 0.0 {
        return Err("mass_density must be finite and strictly positive".into());
    }
    if !input.elastic_modulus.is_finite()
        || !input.thermal_conductivity.is_finite()
        || !input.acoustic_impedance.is_finite()
    {
        return Err("material parameters must be finite".into());
    }
    let density_f32 = input.mass_density as f32;
    if !density_f32.is_finite() {
        return Err("mass_density is outside the supported f32 vertex metadata range".into());
    }

    let vertices = input
        .vertices
        .into_iter()
        .zip(input.normals)
        .zip(input.uvs)
        .map(|((position, normal), uv)| MultiPhysicsVertex {
            position,
            normal,
            uv,
            mass_density: density_f32,
            elastic_modulus: input.elastic_modulus,
            thermal_conductivity: input.thermal_conductivity,
            acoustic_impedance: input.acoustic_impedance,
        })
        .collect();

    let indices = input
        .indices
        .into_iter()
        .map(|index| {
            u32::try_from(index).map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("mesh index {index} exceeds the u32 range"),
                )
            })
        })
        .collect::<Result<Vec<u32>, _>>()?;

    Ok((vertices, indices))
}

fn uniform_density(vertices: &[MultiPhysicsVertex]) -> Result<f64, io::Error> {
    let first = vertices
        .first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "mesh has no vertices"))?
        .mass_density;
    if vertices
        .iter()
        .any(|vertex| (vertex.mass_density - first).abs() > f32::EPSILON * first.abs().max(1.0))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "variable-density composites are not supported by this integration path",
        ));
    }
    Ok(first as f64)
}

fn generate_mock_octahedron() -> (Vec<MultiPhysicsVertex>, Vec<u32>) {
    let positions = [
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, -1.0, 0.0],
    ];
    let vertices = positions
        .into_iter()
        .map(|position| {
            let length = (position[0] * position[0]
                + position[1] * position[1]
                + position[2] * position[2])
                .sqrt();
            MultiPhysicsVertex {
                position,
                normal: [
                    position[0] / length,
                    position[1] / length,
                    position[2] / length,
                ],
                uv: [0.0, 0.0],
                mass_density: 7800.0,
                elastic_modulus: 200.0e9,
                thermal_conductivity: 50.0,
                acoustic_impedance: 46.0e6,
            }
        })
        .collect();

    // Eight outward-oriented faces of an octahedron.
    let indices = vec![
        0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 1, 5, 2, 1, 5, 3, 2, 5, 4, 3, 5, 1, 4,
    ];
    (vertices, indices)
}
