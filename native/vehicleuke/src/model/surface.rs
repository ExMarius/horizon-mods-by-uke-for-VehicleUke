use super::*;

/// Emit a quad with a deterministic outward winding. The same vertex positions are reused by
/// adjacent surfaces so joins are geometric, not overlapping boxes or visual patches.
pub fn quad(part: &mut Part, mut points: [V; 4], material: Material, outward: V) {
    let same = |a: V, b: V| length(sub(a, b)) < 1e-7;
    if same(points[0], points[1]) && !same(points[1], points[2]) {
        points = [points[1], points[2], points[3], points[1]];
    } else if same(points[1], points[2]) && !same(points[2], points[3]) {
        points = [points[0], points[1], points[3], points[0]];
    } else if same(points[2], points[3]) && !same(points[0], points[1]) {
        points = [points[0], points[1], points[2], points[0]];
    }
    let normal = cross(sub(points[1], points[0]), sub(points[2], points[0]));
    if dot(normal, outward) < 0.0 {
        part.face([points[3], points[2], points[1], points[0]], material);
    } else {
        part.face(points, material);
    }
}

/// A continuous, round tube. Adjacent segments share their complete ring of vertices.
pub fn tube(part: &mut Part, path: &[V], radius: f32, segments: usize, material: Material) {
    if path.len() < 2 {
        return;
    }
    let mut rings = Vec::with_capacity(path.len());
    let mut tangents = Vec::with_capacity(path.len());
    for (i, &center) in path.iter().enumerate() {
        let tangent = if i == 0 {
            normalize(sub(path[1], path[0]))
        } else if i + 1 == path.len() {
            normalize(sub(path[i], path[i - 1]))
        } else {
            normalize(sub(path[i + 1], path[i - 1]))
        };
        let reference = if tangent[1].abs() < 0.8 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = normalize(cross(tangent, reference));
        let v = cross(tangent, u);
        let ring = (0..segments)
            .map(|j| {
                let angle = TAU * j as f32 / segments as f32;
                add(
                    center,
                    add(
                        scale(u, radius * angle.cos()),
                        scale(v, radius * angle.sin()),
                    ),
                )
            })
            .collect::<Vec<_>>();
        rings.push(ring);
        tangents.push(tangent);
    }
    for i in 0..rings.len() - 1 {
        for j in 0..segments {
            let k = (j + 1) % segments;
            let a = rings[i][j];
            let b = rings[i][k];
            let c = rings[i + 1][k];
            let d = rings[i + 1][j];
            let outward = normalize(add(sub(a, path[i]), sub(b, path[i])));
            quad(part, [a, b, c, d], material, outward);
        }
    }
    for j in 0..segments {
        let k = (j + 1) % segments;
        quad(
            part,
            [path[0], rings[0][j], rings[0][k], path[0]],
            material,
            scale(tangents[0], -1.0),
        );
        let last = rings.len() - 1;
        quad(
            part,
            [path[last], rings[last][k], rings[last][j], path[last]],
            material,
            tangents[last],
        );
    }
}

/// A closed, shallow panel with a curved front plane. Used for embedded lenses and badges.
pub fn panel(
    part: &mut Part,
    outline: &[[f32; 2]],
    front_z: impl Fn(f32, f32) -> f32,
    depth: f32,
    direction: f32,
    material: Material,
) {
    if outline.len() < 3 {
        return;
    }
    let center = outline
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
    let center = [
        center[0] / outline.len() as f32,
        center[1] / outline.len() as f32,
    ];
    let front = outline
        .iter()
        .map(|&[x, y]| [x, y, front_z(x, y)])
        .collect::<Vec<_>>();
    let back = front
        .iter()
        .map(|&[x, y, z]| [x, y, z - direction * depth])
        .collect::<Vec<_>>();
    let front_center = [center[0], center[1], front_z(center[0], center[1])];
    let back_center = [center[0], center[1], front_center[2] - direction * depth];
    for i in 0..outline.len() {
        let j = (i + 1) % outline.len();
        quad(
            part,
            [front_center, front[i], front[j], front_center],
            material,
            [0.0, 0.0, direction],
        );
        quad(
            part,
            [back_center, back[j], back[i], back_center],
            material,
            [0.0, 0.0, -direction],
        );
        let mid = [
            (outline[i][0] + outline[j][0]) * 0.5,
            (outline[i][1] + outline[j][1]) * 0.5,
        ];
        quad(
            part,
            [back[i], front[i], front[j], back[j]],
            material,
            [mid[0] - center[0], mid[1] - center[1], 0.0],
        );
    }
}

/// Connect a sequence of closed cross-section rings. The ring order is counter-clockwise in XY.
pub fn loft_rings(part: &mut Part, rings: &[Vec<V>], material: Material, caps: bool) {
    if rings.len() < 2 || rings.iter().any(|r| r.len() != rings[0].len()) {
        return;
    }
    let n = rings[0].len();
    for i in 0..rings.len() - 1 {
        for j in 0..n {
            let k = (j + 1) % n;
            let a = rings[i][j];
            let b = rings[i][k];
            let c = rings[i + 1][k];
            let d = rings[i + 1][j];
            let center = rings[i]
                .iter()
                .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
            let center = [center[0] / n as f32, center[1] / n as f32];
            let outward = normalize([
                (a[0] + b[0]) * 0.5 - center[0],
                (a[1] + b[1]) * 0.5 - center[1],
                0.0,
            ]);
            quad(part, [a, b, c, d], material, outward);
        }
    }
    if !caps {
        return;
    }
    let center = |ring: &[V]| {
        ring.iter()
            .fold([0.0, 0.0, 0.0], |a, p| add(a, *p))
            .map(|v| v / n as f32)
    };
    for j in 0..n {
        let k = (j + 1) % n;
        quad(
            part,
            [
                center(&rings[0]),
                rings[0][k],
                rings[0][j],
                center(&rings[0]),
            ],
            material,
            [0.0, 0.0, -1.0],
        );
        let last = rings.len() - 1;
        quad(
            part,
            [
                center(&rings[last]),
                rings[last][j],
                rings[last][k],
                center(&rings[last]),
            ],
            material,
            [0.0, 0.0, 1.0],
        );
    }
}
