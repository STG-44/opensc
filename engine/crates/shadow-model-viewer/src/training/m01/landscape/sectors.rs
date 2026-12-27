//! Split static scenery once, after UVs, tangents and colours are final.
//! Each triangle has exactly one owner. Bevy computes bounds from the actual
//! vertices, so a roof or a strip of asphalt may extend past its cell.
use super::*;
use bevy::mesh::VertexAttributeValues;
use std::collections::BTreeMap;

pub(super) fn split(source: Mesh) -> Vec<Mesh> {
    let Some(Indices::U32(indices)) = source.indices() else {
        return vec![source];
    };
    let Some(VertexAttributeValues::Float32x3(points)) = source.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return vec![source];
    };
    let (faces, tail) = indices.as_chunks::<3>();
    if !tail.is_empty()
        || source.attributes().any(|(_, values)| {
            !matches!(
                values,
                VertexAttributeValues::Float32x2(_)
                    | VertexAttributeValues::Float32x3(_)
                    | VertexAttributeValues::Float32x4(_)
            )
        })
    {
        return vec![source];
    }
    let mut cells = BTreeMap::<[i32; 2], Vec<u32>>::new();
    for face in faces {
        let [a, b, c] = face.map(|index| Vec3::from_array(points[index as usize]));
        let mid = (a + b + c) / 3.;
        let cell = (Vec2::new(mid.x, -mid.z) / (SECTOR * 0.5))
            .floor()
            .as_ivec2();
        cells.entry(cell.to_array()).or_default().extend(face);
    }
    if cells.len() < 2 {
        return vec![source];
    }

    let mut remap = vec![u32::MAX; points.len()];
    let mut originals = Vec::new();
    cells
        .into_values()
        .map(|mut indices| {
            originals.clear();
            for index in &mut indices {
                let original = *index as usize;
                if remap[original] == u32::MAX {
                    remap[original] = originals.len() as u32;
                    originals.push(original);
                }
                *index = remap[original];
            }
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            );
            for (attribute, data) in source.attributes() {
                let values = match data {
                    VertexAttributeValues::Float32x2(v) => {
                        VertexAttributeValues::Float32x2(gather(v, &originals))
                    }
                    VertexAttributeValues::Float32x3(v) => {
                        VertexAttributeValues::Float32x3(gather(v, &originals))
                    }
                    VertexAttributeValues::Float32x4(v) => {
                        VertexAttributeValues::Float32x4(gather(v, &originals))
                    }
                    _ => unreachable!("checked static attributes"),
                };
                mesh.insert_attribute(*attribute, values);
            }
            for &original in &originals {
                remap[original] = u32::MAX;
            }
            mesh.with_inserted_indices(Indices::U32(indices))
        })
        .collect()
}

fn gather<T: Copy>(data: &[T], vertices: &[usize]) -> Vec<T> {
    vertices.iter().map(|&index| data[index]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_cell_face_preserves_winding_and_all_surface_channels() {
        let mut batch = Batch::default();
        let vertices = [
            Vec3::new(97., 1., -10.),
            Vec3::new(103., 2., -10.),
            Vec3::new(103., 2., -12.),
            Vec3::new(97., 1., -12.),
        ];
        batch.face(vertices, Vec3::new(0.5, 0.2, 0.1));
        let mesh = batch.textured(Finish::Track);
        let chunks = split(mesh.clone());
        assert_eq!(chunks.len(), 2);
        let mut faces = Vec::new();
        for cell in chunks {
            assert_eq!(cell.count_vertices(), 3);
            let points = cell
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let mut face = Vec::new();
            for local in cell.indices().unwrap().iter() {
                let original = vertices
                    .iter()
                    .position(|p| p.to_array() == points[local])
                    .unwrap();
                face.push(original);
                for (attribute, values) in mesh.attributes() {
                    let stride = values.get_bytes().len() / vertices.len();
                    let after = cell.attribute(attribute.id).unwrap().get_bytes();
                    assert_eq!(
                        &after[local * stride..(local + 1) * stride],
                        &values.get_bytes()[original * stride..(original + 1) * stride]
                    );
                }
            }
            faces.push(face);
        }
        faces.sort();
        assert_eq!(faces, [vec![0, 1, 2], vec![0, 2, 3]]);
    }
}
