#![forbid(unsafe_code)]
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("usage: {} <file.obj> [preview WxH|info|validate]", args[0]);
        return;
    }
    let text = match fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {}: {e}", args[1]);
            std::process::exit(1);
        }
    };
    let m = match sigmaos_3d_modeling::parse(&text) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("parse error: {e}");
            std::process::exit(1);
        }
    };
    match args.get(2).map(|s| s.as_str()).unwrap_or("info") {
        "preview" => {
            let (w, h) = args
                .get(3)
                .and_then(|s| s.split_once('x'))
                .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                .unwrap_or((80, 24));
            for row in sigmaos_3d_modeling::ascii_preview(&m, w, h) {
                println!("{row}");
            }
        }
        "validate" => {
            let errs = m.validate();
            if errs.is_empty() {
                println!("OK: {} faces, {} vertices", m.faces.len(), m.vertices.len());
            } else {
                for e in errs {
                    println!("ERR {e}");
                }
                std::process::exit(1);
            }
        }
        _ => {
            let tris = m.triangle_count();
            let area = m.surface_area();
            println!(
                "vertices={} faces={} triangles={} area={:.4}",
                m.vertices.len(),
                m.faces.len(),
                tris,
                area
            );
            if let Some(b) = m.bbox() {
                println!(
                    "bbox x:[{:.3},{:.3}] y:[{:.3},{:.3}] z:[{:.3},{:.3}]",
                    b.min.x, b.max.x, b.min.y, b.max.y, b.min.z, b.max.z
                );
            }
            println!(
                "objects={} materials={} groups={}",
                m.objects.len(),
                m.materials.len(),
                m.groups.len()
            );
        }
    }
}
