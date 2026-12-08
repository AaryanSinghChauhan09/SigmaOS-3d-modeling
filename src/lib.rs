#![forbid(unsafe_code)]
//! SigmaOS-3d-modeling — Wavefront OBJ mesh parser & validator.

/// A parsed vertex position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A parsed face (vertex indices, 1-based in file, 0-based here).
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub verts: Vec<usize>,
    pub uvs: Vec<usize>,
    pub normals: Vec<usize>,
}

/// Axis-aligned bounding box (min corner, max corner).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub min: Vertex,
    pub max: Vertex,
}

/// Parsed OBJ model.
#[derive(Debug, Default, Clone)]
pub struct Model {
    pub vertices: Vec<Vertex>,
    pub texcoords: Vec<(f64, f64)>,
    pub normals: Vec<Vertex>,
    pub faces: Vec<Face>,
    pub objects: Vec<String>,
    pub materials: Vec<String>,
    pub groups: Vec<String>,
}

impl Model {
    /// Axis-aligned bounding box.
    pub fn bbox(&self) -> Option<BBox> {
        if self.vertices.is_empty() {
            return None;
        }
        let mut min = Vertex {
            x: f64::MAX,
            y: f64::MAX,
            z: f64::MAX,
        };
        let mut max = Vertex {
            x: f64::MIN,
            y: f64::MIN,
            z: f64::MIN,
        };
        for v in &self.vertices {
            min.x = min.x.min(v.x);
            min.y = min.y.min(v.y);
            min.z = min.z.min(v.z);
            max.x = max.x.max(v.x);
            max.y = max.y.max(v.y);
            max.z = max.z.max(v.z);
        }
        Some(BBox { min, max })
    }

    /// Triangle count (faces with 3 verts; n-gons triangulated as n-2).
    pub fn triangle_count(&self) -> usize {
        self.faces
            .iter()
            .map(|f| {
                if f.verts.len() >= 3 {
                    f.verts.len() - 2
                } else {
                    0
                }
            })
            .sum()
    }

    /// Validate: index bounds + degenerate faces.
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, f) in self.faces.iter().enumerate() {
            for &v in &f.verts {
                if v >= self.vertices.len() {
                    out.push(format!(
                        "face {}: vertex index {} out of range ({} vertices)",
                        i,
                        v,
                        self.vertices.len()
                    ));
                }
            }
            for &n in &f.normals {
                if n >= self.normals.len() {
                    out.push(format!(
                        "face {}: normal index {} out of range ({} normals)",
                        i,
                        n,
                        self.normals.len()
                    ));
                }
            }
            if f.verts.len() < 3 {
                out.push(format!(
                    "face {}: degenerate ({} vertices)",
                    i,
                    f.verts.len()
                ));
            }
        }
        out
    }

    /// Surface area approximation (sum of triangle areas).
    pub fn surface_area(&self) -> f64 {
        let mut total = 0.0;
        for f in &self.faces {
            if f.verts.len() >= 3 {
                // fan triangulation
                for i in 1..f.verts.len() - 1 {
                    if let (Some(a), Some(b), Some(c)) = (
                        self.vertices.get(f.verts[0]),
                        self.vertices.get(f.verts[i]),
                        self.vertices.get(f.verts[i + 1]),
                    ) {
                        let ab = (b.x - a.x, b.y - a.y, b.z - a.z);
                        let ac = (c.x - a.x, c.y - a.y, c.z - a.z);
                        let cx = ab.1 * ac.2 - ab.2 * ac.1;
                        let cy = ab.2 * ac.0 - ab.0 * ac.2;
                        let cz = ab.0 * ac.1 - ab.1 * ac.0;
                        total += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
                    }
                }
            }
        }
        total
    }
}

/// Parse a Wavefront OBJ file.
pub fn parse(text: &str) -> Result<Model, String> {
    let mut m = Model::default();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(kw) = parts.next() else { continue };
        match kw {
            "v" => {
                let nums: Result<Vec<f64>, _> = parts.map(|s| s.parse::<f64>()).collect();
                let n = nums.map_err(|e| format!("line {}: bad vertex: {}", lineno + 1, e))?;
                if n.len() < 3 {
                    return Err(format!("line {}: vertex needs 3 coords", lineno + 1));
                }
                m.vertices.push(Vertex {
                    x: n[0],
                    y: n[1],
                    z: n[2],
                });
            }
            "vt" => {
                let nums: Vec<f64> = parts.filter_map(|s| s.parse().ok()).collect();
                if nums.len() >= 2 {
                    m.texcoords.push((nums[0], nums[1]));
                }
            }
            "vn" => {
                let nums: Result<Vec<f64>, _> = parts.map(|s| s.parse::<f64>()).collect();
                let n = nums.map_err(|e| format!("line {}: bad normal: {}", lineno + 1, e))?;
                if n.len() >= 3 {
                    m.normals.push(Vertex {
                        x: n[0],
                        y: n[1],
                        z: n[2],
                    });
                }
            }
            "f" => {
                let mut face = Face {
                    verts: vec![],
                    uvs: vec![],
                    normals: vec![],
                };
                for tok in parts {
                    // v/vt/vn — OBJ is 1-based, possibly negative (relative)
                    let segs: Vec<&str> = tok.split('/').collect();
                    let vi = segs[0]
                        .parse::<isize>()
                        .map_err(|_| format!("line {}: bad face index '{}'", lineno + 1, tok))?;
                    let to_idx = |i: isize, len: usize| -> Option<usize> {
                        if i > 0 {
                            Some((i - 1) as usize)
                        } else if i < 0 {
                            Some((len as isize + i) as usize)
                        } else {
                            None
                        }
                    };
                    let Some(v) = to_idx(vi, m.vertices.len()) else {
                        return Err(format!("line {}: face index 0 invalid", lineno + 1));
                    };
                    face.verts.push(v);
                    if segs.len() > 1 && !segs[1].is_empty() {
                        if let Ok(uv) = segs[1].parse::<isize>() {
                            if let Some(u) = to_idx(uv, m.texcoords.len()) {
                                face.uvs.push(u);
                            }
                        }
                    }
                    if segs.len() > 2 && !segs[2].is_empty() {
                        if let Ok(n) = segs[2].parse::<isize>() {
                            if let Some(nn) = to_idx(n, m.normals.len()) {
                                face.normals.push(nn);
                            }
                        }
                    }
                }
                if face.verts.len() >= 3 {
                    m.faces.push(face);
                }
            }
            "o" => m.objects.push(parts.collect::<Vec<_>>().join(" ")),
            "usemtl" => m.materials.push(parts.collect::<Vec<_>>().join(" ")),
            "g" => m.groups.push(parts.collect::<Vec<_>>().join(" ")),
            _ => {} // mtllib, s, l, p, etc. ignored
        }
    }
    Ok(m)
}

/// ASCII preview: project vertices onto XY plane.
pub fn ascii_preview(m: &Model, width: usize, height: usize) -> Vec<String> {
    let mut grid = vec![vec![' '; width]; height];
    if let Some(b) = m.bbox() {
        let (minx, miny, maxx, maxy) = (b.min.x, b.min.y, b.max.x, b.max.y);
        let sx = if maxx > minx {
            (width - 1) as f64 / (maxx - minx)
        } else {
            1.0
        };
        let sy = if maxy > miny {
            (height - 1) as f64 / (maxy - miny)
        } else {
            1.0
        };
        for v in &m.vertices {
            let px = ((v.x - minx) * sx).round() as usize;
            let py = ((v.y - miny) * sy).round() as usize;
            if px < width && py < height {
                grid[py][px] = '*';
            }
        }
        // draw edges
        for f in &m.faces {
            for i in 0..f.verts.len() {
                let a = &m.vertices[f.verts[i]];
                let b = &m.vertices[f.verts[(i + 1) % f.verts.len()]];
                let steps = 64;
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    let x = a.x + (b.x - a.x) * t;
                    let y = a.y + (b.y - a.y) * t;
                    let px = ((x - minx) * sx).round() as isize;
                    let py = ((y - miny) * sy).round() as isize;
                    if px >= 0 && px < width as isize && py >= 0 && py < height as isize {
                        grid[py as usize][px as usize] = '.';
                    }
                }
            }
        }
    }
    grid.into_iter().map(|r| r.into_iter().collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cube() {
        let t = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let m = parse(t).unwrap();
        assert_eq!(m.vertices.len(), 4);
        assert_eq!(m.faces.len(), 1);
        assert_eq!(m.triangle_count(), 2);
        assert!(m.validate().is_empty());
    }

    #[test]
    fn negative_indices() {
        let t = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n";
        let m = parse(t).unwrap();
        assert_eq!(m.faces[0].verts, vec![0, 1, 2]);
    }

    #[test]
    fn out_of_range_detected() {
        let t = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 99\n";
        let m = parse(t).unwrap();
        assert!(m.validate().iter().any(|e| e.contains("out of range")));
    }

    #[test]
    fn triangle_mesh_area() {
        // unit right triangle in z=0 plane: legs 1,1 → area 0.5
        let t = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
        let m = parse(t).unwrap();
        assert!((m.surface_area() - 0.5).abs() < 1e-9);
    }
}
