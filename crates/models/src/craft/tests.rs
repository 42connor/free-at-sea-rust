use super::look::{Shot, draw, save, sheet};
use super::*;
use fas_core::vessel::spec;
use glam::{Mat4, vec3};

const EYE: f32 = 1.6;
fn eye(id: VesselId) -> Vec3 { spec(id).seat + Vec3::Y * EYE }
fn at(m: &MeshData, t: &[u32]) -> [Vec3; 3] { [0, 1, 2].map(|j| m.verts[t[j] as usize].pos.into()) }
/// The nearest thing that is not glass along a ray, seen from in front (or from either side).
fn hit(m: &MeshData, o: Vec3, d: Vec3) -> Option<f32> {
    m.indices.chunks_exact(3).filter(|t| m.verts[t[0] as usize].kind[0] != Mat::Glass as u8).filter_map(|t| {
        let [a, b, c] = at(m, t); let (e1, e2) = (b - a, c - a); let p = d.cross(e2); let det = e1.dot(p); if det < 1e-9 { return None; }
        let s = o - a; let u = s.dot(p) / det; let q = s.cross(e1); let v = d.dot(q) / det; let l = e2.dot(q) / det;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && l > 0.02).then_some(l)
    }).min_by(f32::total_cmp)
}
fn all() -> Vec<(VesselId, Model, Vec<(Piece, Model)>)> { ALL.into_iter().map(|id| (id, hull_model(id), pieces(id).iter().map(|q| (*q, piece_model(id, q.n))).collect())).collect() }

#[test]
fn normals_agree_with_faces_and_are_sound() {
    for (id, h, ps) in all() {
        for (n, m) in std::iter::once((99, &h)).chain(ps.iter().map(|p| (p.0.n, &p.1))) {
            assert_eq!(m.lods.len(), 3);
            for (d, (mesh, _)) in m.lods.iter().enumerate() {
                assert!(!mesh.is_empty(), "{id:?} {n} level {d} is empty");
                let mut bad = 0;
                for t in mesh.indices.chunks_exact(3) {
                    let [a, b, c] = at(mesh, t); assert!(a.is_finite() && b.is_finite() && c.is_finite(), "{id:?} {n}");
                    let f = (b - a).cross(c - a); if f.length() < 1e-7 { continue; } let f = f.normalize();
                    for j in t { let v = mesh.verts[*j as usize].normal; if vec3(v[0] as f32, v[1] as f32, v[2] as f32).normalize_or_zero().dot(f) < 0.0 { bad += 1; } }
                }
                assert!(bad * 100 <= mesh.indices.len(), "{id:?} piece {n} level {d}: {bad} of {} corners look the wrong way", mesh.indices.len());
            }
        }
    }
}
/// From far off on every side, what is met first must face out (a face turned in would be a hole).
#[test]
fn faces_look_out() {
    for (id, h, ps) in all() {
        for (n, m) in std::iter::once((99, &h)).chain(ps.iter().map(|p| (p.0.n, &p.1))) {
            let m = &m.lods[1].0; let (a, b) = m.bounds(); let (mid, r) = ((a + b) * 0.5, (b - a).length()); let (mut seen, mut wrong) = (0, 0); let mut where_ = vec![];
            for k in 0..500 {
                let y = 1.0 - (k as f32 + 0.5) / 250.0; let s = (1.0 - y * y).sqrt(); let t = k as f32 * 2.399963; let d = vec3(s * t.cos(), y, s * t.sin());
                let j = vec3((k as f32 * 0.713).fract() - 0.5, (k as f32 * 0.377).fract() - 0.5, (k as f32 * 0.531).fract() - 0.5) * (b - a) * 0.7;
                let (o, d) = (mid + j + d * r * 2.0, -d);
                let mut best: Option<(f32, bool)> = None;
                for t in m.indices.chunks_exact(3) { let [a, b, c] = at(m, t); let (e1, e2) = (b - a, c - a); let p = d.cross(e2); let det = e1.dot(p); if det.abs() < 1e-9 { continue; } let s = o - a; let u = s.dot(p) / det; let q = s.cross(e1); let v = d.dot(q) / det; let l = e2.dot(q) / det; if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && best.is_none_or(|b| l < b.0 - 1e-4 || (l < b.0 + 1e-4 && det > 0.0)) { best = Some((l, det > 0.0)); } }
                if let Some((l, ok)) = best { seen += 1; if !ok { wrong += 1; where_.push(o + d * l); } }
            }
            println!("{id:?} {n}: {wrong} of {seen}"); if wrong * 50 > seen { println!("   {:?}", &where_[..where_.len().min(8)]); }
            assert!(wrong * 12 <= seen, "{id:?} piece {n}: {wrong} of {seen} rays meet a face from behind at {:?}", &where_[..where_.len().min(6)]);
        }
    }
}
#[test]
fn sizes_are_the_specs() {
    for (id, h, ps) in all() {
        let s = spec(id); let (mut a, mut b) = h.lods[0].0.bounds(); let hull = (a, b);
        for (p, m) in &ps { let (c, d) = m.lods[0].0.bounds(); a = a.min(c + p.pivot); b = b.max(d + p.pivot); }
        println!("{id:?}: x {:.2}..{:.2} ({:.2}, spec {}) y {:.2}..{:.2} z {:.2}..{:.2} (beam spec {}) tris {:?}", a.x, b.x, b.x - a.x, s.length, a.y, b.y, a.z, b.z, s.beam, h.lods.iter().map(|l| l.0.triangles()).collect::<Vec<_>>());
        let long = (b.x - a.x).min(hull.1.x - hull.0.x + 1.5); assert!((long / s.length - 1.0).abs() < 0.12, "{id:?} is {long} long, her spec says {}", s.length);
        assert!((b.x + a.x).abs() * 0.5 < s.length * 0.12, "{id:?} is not amidships on her origin: {a} {b}");
        println!("   pieces {:?}", ps.iter().map(|p| p.1.lods.iter().map(|l| l.0.triangles()).collect::<Vec<_>>()).collect::<Vec<_>>());
        // What a level may weigh: 3,000 or so near to for the small ones and 6,000 for the big, a quarter or so of that next, a few hundred from afar.
        let big = matches!(id, VesselId::Tug | VesselId::Srn6 | VesselId::Plane | VesselId::Mbr2 | VesselId::Be12 | VesselId::Be200 | VesselId::Lun | VesselId::Blimp | VesselId::V6 | VesselId::Truck | VesselId::Balloon);
        for (d, most) in [if big { 6100 } else { 3050 }, if big { 1500 } else { 1100 }, if big { 580 } else { 320 }].into_iter().enumerate() { let t = h.lods[d].0.triangles(); assert!(t <= most, "{id:?}: {t} triangles at level {d}, {most} at most"); }
        assert!(h.lods[2].1 >= 2000.0 && h.lods[0].1 < h.lods[1].1 && h.lods[1].1 < h.lods[2].1);
    }
}
#[test]
fn the_helm_sees_ahead() {
    for (id, h, ps) in all() {
        let e = eye(id); let mut dark = 0; let mut n = 0; let mut what = vec![];
        for y in -5..=5 { for z in -10..=10 { let (p, w) = (y as f32 * 2.0f32, z as f32 * 2.0f32); let d = vec3(1.0, p.to_radians().tan(), w.to_radians().tan()).normalize(); n += 1;
            let l = std::iter::once(hit(&h.lods[0].0, e, d)).chain(ps.iter().filter(|p| p.0.moves != Moves::Prop).map(|p| hit(&p.1.lods[0].0, e - p.0.pivot, d))).flatten().min_by(f32::total_cmp);
            if let Some(l) = l { if l < 2.5 { dark += 1; what.push((p, w, l)); } else if p >= 0.0 { dark += 1; what.push((p, w, l)); } } } }
        println!("{id:?}: {dark} of {n} shut off {:?}", &what[..what.len().min(6)]);
        assert!(dark * 100 <= n * 20, "{id:?}: {dark} of {n} looks ahead are blocked: {:?}", &what[..what.len().min(12)]);
        assert!(hit(&h.lods[0].0, e, vec3(1.0, 0.03, 0.013).normalize()).is_none_or(|l| l > 60.0), "{id:?}: something dead ahead of the eye");
    }
}
#[test]
#[ignore = "timing: run in release"]
fn quick_to_build() {
    // The best of many, as other work on the machine only ever adds.
    let best = |n: usize, f: &dyn Fn()| (0..n).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f32() * 1e3 }).fold(f32::MAX, f32::min);
    println!("all vessels: {:.1} ms at best", best(30, &|| { let mut l = Library::default(); add(&mut l); std::hint::black_box(&l); }));
    let mut sum = 0.0;
    for id in ALL {
        let whole = best(12, &|| { std::hint::black_box(hull_model(id)); });
        let parts = best(12, &|| for q in pieces(id) { std::hint::black_box(piece_model(id, q.n)); });
        let bare = best(12, &|| for d in 0..3u8 { let mut k = super::shop::K::new(d, spec(id).length); super::hull(id, &mut k); std::hint::black_box(k.mesh()); });
        sum += whole + parts;
        println!("{id:?} {whole:.2} ms ({bare:.2} before the shading), pieces {parts:.2} ms");
    }
    println!("one after another: {sum:.1} ms");
}
/// Pictures of them all, or of those named in LOOK (`LOOK=Tug,Skiff`).
#[test]
#[ignore = "pictures: run by hand"]
fn pictures() {
    let only = std::env::var("LOOK").unwrap_or_default(); let d: usize = std::env::var("LEVEL").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    std::thread::scope(|s| for id in ALL {
        let name = format!("{id:?}"); if !only.is_empty() && !only.split(',').any(|o| o == name) { continue; }
        s.spawn(move || {
            let h = hull_model(id); let ps: Vec<_> = pieces(id).iter().map(|q| (*q, piece_model(id, q.n))).collect();
            let mut v = vec![(&h.lods[d].0, Mat4::IDENTITY)]; v.extend(ps.iter().map(|(p, m)| (&m.lods[d].0, Mat4::from_translation(p.pivot) * if p.moves == Moves::Boom { Mat4::from_rotation_y(-0.35) } else { Mat4::IDENTITY })));
            let (a, b) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), (m, t)| { let (c, e) = m.bounds(); let o = t.w_axis.truncate(); (a.min(c + o), b.max(e + o)) }); let mid = (a + b) * 0.5; let r = (b - a).length() * 0.5; let sea = !spec(id).floats && !spec(id).hovers;
            let (w, hh) = (640, 420); let see = |dir: Vec3, k: f32| Shot { eye: mid + dir.normalize() * r * k, at: mid, fov: 32.0 };
            let mut pics: Vec<_> = [see(vec3(0.8, 0.32, 0.75), 3.0), see(vec3(0.02, 0.06, 1.0), 2.9), see(vec3(-0.85, 0.42, 0.7), 3.0), see(vec3(0.35, 1.0, 0.5), 3.1)].iter().map(|s| draw(&v, s, w, hh, sea)).collect();
            let e = eye(id); let eyed: Vec<_> = v.clone();
            pics.push(draw(&eyed, &Shot { eye: e, at: e + vec3(1.0, -0.12, 0.0), fov: 70.0 }, w, hh, true)); pics.push(draw(&eyed, &Shot { eye: e, at: e + vec3(1.0, -0.75, 0.0), fov: 80.0 }, w, hh, true));
            save(&sheet(&pics, 2), &format!("{}{}", name.to_lowercase(), if d > 0 { format!("-{d}") } else { String::new() }));
        });
    });
}
