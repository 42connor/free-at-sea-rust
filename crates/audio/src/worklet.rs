//! The doors web/audio-worklet.js comes in by: plain C calls on one synth, no wasm-bindgen. Only its own thread calls them.
use crate::*;
const MOST: usize = 1024;
pub struct Unit { synth: Synth, left: [f32; MOST], right: [f32; MOST], words: [f32; FIELDS] }
type At = *mut Unit;

/// Made once and kept for good: every other call is given what this gives back.
#[unsafe(no_mangle)]
pub extern "C" fn fas_audio_new(rate: f32, seed: u32) -> At { Box::into_raw(Box::new(Unit { synth: Synth::seeded(rate, seed), left: [0.0; MOST], right: [0.0; MOST], words: [0.0; FIELDS] })) }
/// Where the sound is after `fas_audio_render`, and where a message's numbers are put before `fas_audio_hear`.
/// # Safety
/// `u` must have come from `fas_audio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fas_audio_left(u: At) -> *const f32 { unsafe { (&raw const (*u).left).cast() } }
/// # Safety
/// `u` must have come from `fas_audio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fas_audio_right(u: At) -> *const f32 { unsafe { (&raw const (*u).right).cast() } }
/// # Safety
/// `u` must have come from `fas_audio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fas_audio_words(u: At) -> *mut f32 { unsafe { (&raw mut (*u).words).cast() } }
/// Takes in the message standing in the words: 0 a cue (number, gain, pan, far), 1 a scene, 2 the volumes, 3 a warning (close, pan).
/// # Safety
/// `u` must have come from `fas_audio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fas_audio_hear(u: At, kind: u32) {
    let Unit { synth, words: w, .. } = unsafe { &mut *u };
    match kind {
        0 => synth.cue(from_number(w[0] as u8), w[1], w[2], w[3]),
        1 => synth.scene(Scene::from_numbers(w)),
        2 => synth.volumes(Volumes { master: w[0], effects: w[1], ambience: w[2], music: w[3] }),
        3 => synth.warn(w[0] > 0.5, w[1]),
        _ => {}
    }
}
/// # Safety
/// `u` must have come from `fas_audio_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fas_audio_render(u: At, n: u32) { let u = unsafe { &mut *u }; let n = (n as usize).min(MOST); u.synth.render(&mut u.left[..n], &mut u.right[..n]); }
