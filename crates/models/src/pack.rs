//! A library (or a part of one) as bytes and back: how a worker hands over the models it made.
use crate::{Library, Name};
use fas_draw::{MeshData, Model, ModelId, Vertex};
/// Head: the length of a JSON list of (names, lods as [far, vertices, indices]), that list, then every vertex, then every index.
type Head = Vec<(Vec<Name>, Vec<(f32, u32, u32)>)>;
impl Library {
    pub fn pack(&self) -> Vec<u8> {
        let mut names: Vec<Vec<Name>> = vec![vec![]; self.models.len()];
        for (n, id) in &self.names { if let Some(l) = names.get_mut(id.0 as usize) { l.push(*n); } }
        let head: Head = names.into_iter().zip(&self.models).map(|(n, m)| (n, m.lods.iter().map(|(d, far)| (*far, d.verts.len() as u32, d.indices.len() as u32)).collect())).collect();
        let head = serde_json::to_vec(&head).unwrap_or_default();
        let mut out = (head.len() as u32).to_le_bytes().to_vec(); out.extend(head);
        for (d, _) in self.models.iter().flat_map(|m| &m.lods) { out.extend_from_slice(bytemuck::cast_slice(&d.verts)); }
        for (d, _) in self.models.iter().flat_map(|m| &m.lods) { out.extend_from_slice(bytemuck::cast_slice(&d.indices)); }
        out
    }
    /// None if the bytes are not whole.
    pub fn unpack(b: &[u8]) -> Option<Self> {
        let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
        let head: Head = serde_json::from_slice(b.get(4..4usize.checked_add(n)?)?).ok()?;
        let mut at = 4 + n; let mut l = Library::default();
        let mut take = |bytes: usize| { let s = b.get(at..at.checked_add(bytes)?)?; at += bytes; Some(s) };
        for (names, lods) in &head {
            let id = ModelId(l.models.len() as u16); let mut m = Model::default();
            for &(far, v, _) in lods { let s = take(v as usize * size_of::<Vertex>())?; m.lods.push((MeshData { verts: bytemuck::allocation::pod_collect_to_vec(s), indices: vec![] }, far)); }
            l.models.push(m); for n in names { l.names.insert(*n, id); }
        }
        for ((_, lods), m) in head.iter().zip(&mut l.models) { for (&(_, _, i), d) in lods.iter().zip(&mut m.lods) { d.0.indices = bytemuck::allocation::pod_collect_to_vec(take(i as usize * 4)?); } }
        Some(l)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let whole = Library::build();
        let sent = Library::of((0..crate::PARTS).map(|k| Library::unpack(&Library::part(k).pack()).expect("whole")));
        assert_eq!(whole.models.len(), sent.models.len()); assert_eq!(whole.names, sent.names);
        for (a, b) in whole.models.iter().zip(&sent.models) { assert!(a.lods == b.lods); }
        let p = Library::part(1).pack(); println!("props pack to {} kB", p.len() / 1024);
        for cut in [0, 3, 4, 40, p.len() - 1] { assert!(Library::unpack(&p[..cut]).is_none()); }
    }
}
#[cfg(test)]
mod weigh {
    use super::*;
    /// What each part weighs and takes: `cargo test --profile fast -p fas_models weigh -- --nocapture --ignored`.
    #[test] #[ignore]
    fn parts() {
        let names = ["kit", "props", "finds", "craft", "life", "myth", "flora", "people"]; let mut all = (0, 0, 0.0);
        for (k, n) in names.iter().enumerate() {
            let t = std::time::Instant::now(); let l = Library::part(k); let ms = t.elapsed().as_secs_f32() * 1e3;
            let d = || l.models.iter().flat_map(|m| &m.lods); let (v, i) = (d().map(|d| d.0.verts.len()).sum::<usize>(), d().map(|d| d.0.indices.len()).sum::<usize>());
            let odd = l.models.iter().flat_map(|m| &m.lods).map(|d| { let mut s: Vec<[u8; 24]> = d.0.verts.iter().map(|v| *bytemuck::from_bytes::<[u8; 24]>(bytemuck::bytes_of(v))).collect(); s.sort_unstable(); s.dedup(); s.len() }).sum::<usize>();
            println!("{n:7} {:4} models {v:8} verts ({odd} unlike) {:8} tris {:6.1} MB {ms:6.0} ms", l.models.len(), i / 3, (v * 24 + i * 4) as f32 / 1e6); all = (all.0 + v, all.1 + i / 3, all.2 + ms);
        }
        println!("all {} verts {} tris {:.0} ms one after another", all.0, all.1, all.2);
    }
}
