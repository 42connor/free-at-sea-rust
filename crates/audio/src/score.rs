//! What is written down: the tunes. Eight are the TypeScript game's (music.ts), note for note; five are new, for the
//! title, the dusk, the open ocean, the north and the seas that should not be there. music.rs plays them, never twice alike.

/// A note of a tune: where in the bar (steps), its pitch (semitones over the key's home), how long (steps).
pub type Note = (u8, i8, u8);
pub type Hit = (u8, f32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Inst { Ukulele, Guitar, Whistle, Steel, Marimba, Kalimba, MusicBox, Glass, Bell, Pad, Bass, Shaker, Clap, Tom, Drip }
/// The tune; the tune shadowed some steps of the scale off; the chord struck together, broken, or held; a bass line; a beat.
#[derive(Clone, Copy, Debug)]
pub enum Part { Melody, Harmony(i8), Comp(&'static [Hit]), Arp(&'static [Hit]), Held, Line(&'static [Note]), Beat(&'static [Hit]) }
#[derive(Clone, Copy, Debug)]
pub struct Layer { pub part: Part, pub inst: Inst, /// How full the piece must be before it comes in, 0..1.
    pub from: f32, pub gain: f32, pub octave: f32, pub echo: bool }
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub name: &'static str, /// Home, Hz.
    pub tonic: f32, pub scale: &'static [i8], pub bpm: f32, pub beat: u8, pub bar: u8, /// How late the off steps fall, as a share of a step.
    pub swing: f32, /// How dull the whole is, Hz.
    pub tone: f32, pub motifs: &'static [&'static [Note]], /// Which motif each bar plays; -1 for none.
    pub form: [i8; 8], /// Each bar's chord, by its step of the scale, 1..7.
    pub chords: [u8; 8], pub size: usize, pub layers: &'static [Layer],
}
const fn layer(part: Part, inst: Inst, from: f32, gain: f32, octave: f32, echo: bool) -> Layer { Layer { part, inst, from, gain, octave, echo } }
use Inst::*;
use Part::*;

pub const MAJOR: &[i8] = &[0, 2, 4, 5, 7, 9, 11];
const LYDIAN: &[i8] = &[0, 2, 4, 6, 7, 9, 11];
const MIXOLYDIAN: &[i8] = &[0, 2, 4, 5, 7, 9, 10];
const DORIAN: &[i8] = &[0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: &[i8] = &[0, 1, 3, 5, 7, 8, 10];
const HARMONIC_MINOR: &[i8] = &[0, 2, 3, 5, 7, 8, 11];
const EIGHTHS_68: &[Hit] = &[(0, 0.6), (2, 0.35), (4, 0.35), (6, 0.6), (8, 0.35), (10, 0.35)];
const EIGHTHS_44: &[Hit] = &[(0, 0.3), (2, 0.55), (4, 0.3), (6, 0.55), (8, 0.3), (10, 0.55), (12, 0.3), (14, 0.55)];
const ROLL_68: &[Hit] = &[(0, 0.8), (2, 0.45), (4, 0.5), (6, 0.65), (8, 0.45), (10, 0.5)];

pub const TITLE: usize = 0;
pub const SHANTY: usize = 1;
pub const BOWLINE: usize = 2;
pub const MOORING: usize = 3;
pub const LULLABY: usize = 4;
pub const KELP: usize = 5;
pub const SQUALL: usize = 6;
pub const WALK: usize = 7;
pub const REEL: usize = 8;
pub const LAST_LIGHT: usize = 9;
pub const BLUE: usize = 10;
pub const NORTH: usize = 11;
pub const BELLS: usize = 12;

pub static PIECES: [Piece; 13] = [
    // The shanty, remembered: half as fast, opened out, over a rolling guitar.
    Piece {
        name: "Free at Sea", tonic: 293.66, scale: MAJOR, bpm: 56.0, beat: 6, bar: 12, swing: 0.0, tone: 9000.0,
        motifs: &[&[(0, 7, 6), (6, 4, 6)], &[(0, 2, 4), (4, 4, 2), (6, 0, 6)], &[(0, 7, 4), (4, 9, 2), (6, 12, 6)], &[(0, 9, 6), (6, 7, 6)], &[(0, 4, 4), (4, 2, 8)], &[(0, 0, 12)]],
        form: [0, 1, 2, 3, 0, 1, 4, 5], chords: [1, 6, 4, 5, 1, 4, 5, 1], size: 3,
        layers: &[
            layer(Arp(ROLL_68), Guitar, 0.0, 1.0, -1.0, false), layer(Held, Inst::Pad, 0.0, 1.0, -1.0, false), layer(Melody, Whistle, 0.2, 0.9, 1.0, true),
            layer(Line(&[(0, 0, 11)]), Inst::Bass, 0.35, 0.8, -2.0, false), layer(Harmony(-2), Kalimba, 0.55, 0.5, 1.0, true), layer(Comp(&[(0, 0.5), (6, 0.35)]), Ukulele, 0.7, 0.5, 0.0, false),
        ],
    },
    Piece {
        name: "Shanty for a Small Tug", tonic: 293.66, scale: MAJOR, bpm: 96.0, beat: 6, bar: 12, swing: 0.0, tone: 12000.0,
        motifs: &[&[(0, 7, 4), (4, 4, 2), (6, 0, 4), (10, 4, 2)], &[(0, 7, 2), (2, 9, 2), (4, 11, 2), (6, 12, 6)], &[(0, 9, 4), (4, 7, 2), (6, 4, 4), (10, 2, 2)], &[(0, 2, 2), (2, 4, 2), (4, 2, 2), (6, 0, 6)]],
        form: [0, 1, 0, 2, 0, 1, 2, 3], chords: [1, 5, 1, 4, 1, 5, 2, 1], size: 3,
        layers: &[
            layer(Melody, Whistle, 0.0, 0.9, 1.0, false), layer(Comp(&[(0, 1.0), (4, 0.55), (6, 0.8), (10, 0.55)]), Ukulele, 0.0, 0.9, 0.0, false), layer(Line(&[(0, 0, 4), (6, 7, 4)]), Inst::Bass, 0.3, 1.0, -2.0, false),
            layer(Beat(EIGHTHS_68), Shaker, 0.5, 1.0, 0.0, false), layer(Harmony(-2), Kalimba, 0.65, 0.7, 1.0, true),
        ],
    },
    Piece {
        name: "Bowline Jig", tonic: 392.0, scale: MAJOR, bpm: 88.0, beat: 6, bar: 12, swing: 0.0, tone: 12000.0,
        motifs: &[&[(0, 0, 2), (2, 2, 2), (4, 4, 2), (6, 7, 4), (10, 4, 2)], &[(0, 5, 2), (2, 4, 2), (4, 2, 2), (6, 4, 6)], &[(0, 9, 4), (4, 7, 2), (6, 4, 2), (8, 7, 2), (10, 9, 2)], &[(0, 7, 2), (2, 4, 2), (4, 2, 2), (6, 0, 6)]],
        form: [0, 1, 0, 3, 2, 1, 2, 3], chords: [1, 4, 1, 5, 6, 4, 5, 1], size: 3,
        layers: &[
            layer(Melody, Ukulele, 0.0, 1.3, 0.0, false), layer(Comp(&[(0, 1.0), (2, 0.45), (6, 0.8), (8, 0.45)]), Guitar, 0.0, 0.7, -1.0, false), layer(Line(&[(0, 0, 5), (6, -5, 5)]), Inst::Bass, 0.25, 1.0, -2.0, false),
            layer(Beat(EIGHTHS_68), Shaker, 0.45, 1.0, 0.0, false), layer(Harmony(2), Whistle, 0.6, 0.6, 0.0, true),
        ],
    },
    Piece {
        name: "Lazy Mooring", tonic: 349.23, scale: MAJOR, bpm: 84.0, beat: 4, bar: 16, swing: 0.15, tone: 12000.0,
        motifs: &[&[(0, 7, 3), (3, 9, 3), (6, 7, 4), (10, 4, 6)], &[(0, 5, 2), (2, 4, 2), (4, 2, 4), (8, 0, 3), (11, 2, 5)], &[(0, 12, 3), (3, 9, 3), (6, 7, 2), (8, 9, 6), (14, 7, 2)], &[(0, 4, 3), (3, 2, 3), (6, 0, 10)]],
        form: [0, 1, 0, 3, 2, 1, 2, 3], chords: [1, 5, 1, 1, 4, 5, 2, 1], size: 3,
        layers: &[
            layer(Melody, Steel, 0.0, 1.0, 0.0, true), layer(Line(&[(0, 0, 5), (6, 7, 2), (8, 0, 4), (12, 7, 2), (14, 12, 2)]), Inst::Bass, 0.0, 1.0, -2.0, false), layer(Comp(&[(2, 0.5), (6, 0.65), (10, 0.5), (14, 0.65)]), Ukulele, 0.3, 0.65, 0.0, false),
            layer(Beat(EIGHTHS_44), Shaker, 0.45, 1.0, 0.0, false), layer(Harmony(-2), Steel, 0.65, 0.55, 0.0, true), layer(Beat(&[(6, 0.5), (14, 0.6)]), Tom, 0.8, 0.5, 1.0, false),
        ],
    },
    Piece {
        name: "Lantern Lullaby", tonic: 311.13, scale: MAJOR, bpm: 66.0, beat: 4, bar: 12, swing: 0.0, tone: 8000.0,
        motifs: &[&[(0, 7, 4), (4, 4, 4), (8, 0, 4)], &[(0, 2, 4), (4, 4, 2), (6, 5, 2), (8, 4, 4)], &[(0, 9, 8), (8, 7, 4)], &[(0, 4, 4), (4, 2, 4), (8, 0, 4)], &[(0, 0, 12)]],
        form: [0, 1, 0, 2, 0, 1, 3, 4], chords: [1, 2, 1, 4, 1, 2, 5, 1], size: 3,
        layers: &[
            layer(Held, Inst::Pad, 0.0, 1.0, -1.0, false), layer(Melody, MusicBox, 0.0, 1.0, 1.0, true), layer(Arp(&[(0, 0.7), (4, 0.45), (8, 0.45)]), Kalimba, 0.3, 0.6, 0.0, false),
            layer(Line(&[(0, 0, 12)]), Inst::Bass, 0.45, 0.6, -2.0, false), layer(Harmony(-2), Kalimba, 0.65, 0.5, 1.0, true),
        ],
    },
    Piece {
        name: "Kelp Light", tonic: 293.66, scale: LYDIAN, bpm: 54.0, beat: 2, bar: 8, swing: 0.0, tone: 1500.0,
        motifs: &[&[(0, 9, 4), (4, 6, 2), (6, 7, 2)], &[(0, 4, 6)], &[(2, 11, 2), (4, 9, 4)], &[(0, 7, 8)]],
        form: [0, 1, -1, 2, 0, 3, -1, -1], chords: [1, 2, 1, 2, 6, 1, 2, 1], size: 4,
        layers: &[
            layer(Held, Inst::Pad, 0.0, 1.1, -1.0, false), layer(Melody, Glass, 0.0, 1.0, 1.0, true), layer(Beat(&[(3, 0.6), (6, 0.35)]), Drip, 0.2, 1.0, 1.0, true),
            layer(Line(&[(0, 0, 8)]), Inst::Bass, 0.45, 0.6, -2.0, false), layer(Arp(&[(1, 0.45), (3, 0.3), (5, 0.4), (7, 0.3)]), Kalimba, 0.6, 0.45, 0.0, true),
        ],
    },
    Piece {
        name: "Squall", tonic: 261.63, scale: HARMONIC_MINOR, bpm: 88.0, beat: 4, bar: 16, swing: 0.0, tone: 2000.0,
        motifs: &[&[(0, 7, 4), (4, 8, 4), (8, 7, 4), (12, 3, 4)], &[(0, 7, 4), (4, 8, 2), (6, 11, 2), (8, 12, 8)]],
        form: [-1, -1, -1, 0, -1, -1, -1, 1], chords: [1, 6, 4, 5, 1, 6, 4, 5], size: 3,
        layers: &[
            layer(Line(&[(0, 0, 2), (2, 0, 2), (4, 0, 2), (6, 0, 2), (8, 0, 2), (10, 0, 2), (12, 0, 2), (14, 0, 2)]), Inst::Bass, 0.0, 0.8, -2.0, false), layer(Beat(&[(0, 1.0), (11, 0.5)]), Tom, 0.0, 1.0, 0.0, false), layer(Melody, Marimba, 0.0, 1.1, 0.0, true),
            layer(Held, Inst::Pad, 0.3, 0.8, -1.0, false), layer(Beat(&[(6, 0.5), (12, 0.65), (14, 0.8)]), Tom, 0.55, 0.8, 0.5, false), layer(Beat(EIGHTHS_44), Shaker, 0.7, 0.7, 0.0, false),
        ],
    },
    Piece {
        name: "Mayor's Walk", tonic: 233.08, scale: MAJOR, bpm: 92.0, beat: 4, bar: 16, swing: 0.08, tone: 12000.0,
        motifs: &[&[(0, 0, 2), (2, 2, 2), (4, 4, 4), (10, 7, 2), (12, 4, 4)], &[(0, 5, 2), (2, 4, 2), (4, 2, 2), (6, 0, 4), (12, 2, 4)], &[(0, 7, 3), (3, 9, 3), (6, 7, 2), (8, 5, 4), (12, 4, 4)], &[(0, 2, 4), (4, -1, 4), (8, 0, 8)]],
        form: [0, 1, 0, 2, 0, 1, 2, 3], chords: [1, 4, 6, 5, 1, 4, 2, 1], size: 3,
        layers: &[
            layer(Arp(&[(0, 0.8), (3, 0.5), (6, 0.6), (10, 0.5), (12, 0.6)]), Marimba, 0.0, 0.8, 0.0, false), layer(Line(&[(0, 0, 4), (6, 7, 2), (8, 12, 3), (12, 7, 4)]), Inst::Bass, 0.0, 1.0, -1.0, false), layer(Melody, Marimba, 0.2, 1.1, 1.0, false),
            layer(Beat(EIGHTHS_44), Shaker, 0.45, 0.9, 0.0, false), layer(Harmony(-2), Kalimba, 0.6, 0.55, 1.0, true), layer(Beat(&[(4, 0.6), (12, 0.6)]), Clap, 0.75, 0.6, 0.0, false), layer(Held, Inst::Pad, 0.85, 0.6, 0.0, false),
        ],
    },
    Piece {
        name: "Lantern Reel", tonic: 440.0, scale: MAJOR, bpm: 92.0, beat: 8, bar: 16, swing: 0.0, tone: 12000.0,
        motifs: &[&[(0, 0, 2), (2, 4, 2), (4, 7, 2), (6, 4, 2), (8, 0, 2), (10, 4, 2), (12, 7, 2), (14, 9, 2)], &[(0, 7, 2), (2, 9, 2), (4, 7, 2), (6, 4, 2), (8, 2, 2), (10, 4, 2), (12, 2, 2), (14, -1, 2)], &[(0, 12, 2), (2, 11, 2), (4, 9, 2), (6, 7, 2), (8, 9, 2), (10, 7, 2), (12, 4, 2), (14, 2, 2)], &[(0, 4, 2), (2, 2, 2), (4, 0, 2), (6, -1, 2), (8, 0, 8)]],
        form: [0, 1, 0, 3, 2, 1, 2, 3], chords: [1, 5, 1, 1, 4, 5, 2, 1], size: 3,
        layers: &[
            layer(Melody, Whistle, 0.0, 0.8, 0.0, false), layer(Comp(&[(0, 0.9), (4, 0.6), (8, 0.8), (12, 0.6)]), Ukulele, 0.0, 0.9, 0.0, false), layer(Line(&[(0, 0, 4), (8, 7, 4)]), Inst::Bass, 0.2, 1.0, -2.0, false), layer(Beat(EIGHTHS_44), Shaker, 0.2, 0.9, 0.0, false),
            layer(Beat(&[(4, 0.8), (12, 0.8)]), Clap, 0.35, 0.7, 0.0, false), layer(Harmony(-2), Marimba, 0.6, 0.6, 0.0, false), layer(Beat(&[(0, 0.7), (8, 0.5)]), Tom, 0.75, 0.6, 0.0, false),
        ],
    },
    // The day going: a tune that climbs to look back, and comes down.
    Piece {
        name: "Last of the Light", tonic: 196.0, scale: MAJOR, bpm: 62.0, beat: 4, bar: 12, swing: 0.0, tone: 7000.0,
        motifs: &[&[(0, 4, 4), (4, 7, 4), (8, 9, 4)], &[(0, 7, 8), (8, 4, 4)], &[(0, 12, 4), (4, 11, 4), (8, 7, 4)], &[(0, 2, 4), (4, 4, 4), (8, 2, 4)], &[(0, 0, 12)]],
        form: [0, 1, 2, 1, 0, 1, 3, 4], chords: [1, 3, 4, 1, 6, 4, 5, 1], size: 3,
        layers: &[
            layer(Arp(&[(0, 0.8), (2, 0.4), (4, 0.5), (6, 0.4), (8, 0.5), (10, 0.35)]), Guitar, 0.0, 0.9, 0.0, false), layer(Melody, Kalimba, 0.1, 1.0, 1.0, true), layer(Held, Inst::Pad, 0.25, 0.9, 0.0, false),
            layer(Line(&[(0, 0, 11)]), Inst::Bass, 0.4, 0.7, -1.0, false), layer(Harmony(2), Whistle, 0.6, 0.4, 1.0, true),
        ],
    },
    // Nothing from here to the edge: long notes a long way apart.
    Piece {
        name: "Blue Distance", tonic: 220.0, scale: MIXOLYDIAN, bpm: 60.0, beat: 4, bar: 16, swing: 0.0, tone: 6000.0,
        motifs: &[&[(0, 0, 6), (6, 7, 10)], &[(0, 9, 4), (4, 7, 4), (8, 4, 8)], &[(0, 10, 6), (6, 9, 2), (8, 7, 8)], &[(0, 2, 4), (4, 4, 4), (8, 0, 8)]],
        form: [0, 1, -1, 2, 0, 1, 3, -1], chords: [1, 4, 1, 7, 1, 4, 4, 1], size: 3,
        layers: &[
            layer(Held, Inst::Pad, 0.0, 1.1, 0.0, false), layer(Melody, Whistle, 0.0, 0.8, 1.0, true), layer(Arp(&[(0, 0.7), (3, 0.4), (6, 0.5), (10, 0.4)]), Guitar, 0.25, 0.8, 0.0, true),
            layer(Line(&[(0, 0, 14)]), Inst::Bass, 0.4, 0.8, -1.0, false), layer(Beat(&[(0, 0.5), (10, 0.25)]), Tom, 0.65, 0.5, 0.0, true), layer(Harmony(-2), Glass, 0.6, 0.5, 2.0, true),
        ],
    },
    // Cold water under a low sun.
    Piece {
        name: "White Water North", tonic: 329.63, scale: DORIAN, bpm: 54.0, beat: 2, bar: 8, swing: 0.0, tone: 5000.0,
        motifs: &[&[(0, 7, 3), (3, 9, 1), (4, 7, 4)], &[(0, 3, 4), (4, 2, 4)], &[(0, 10, 3), (3, 9, 1), (4, 7, 2), (6, 5, 2)], &[(0, 0, 8)]],
        form: [0, 1, -1, 2, 0, 1, 3, -1], chords: [1, 4, 1, 7, 1, 5, 1, 1], size: 3,
        layers: &[
            layer(Held, Inst::Pad, 0.0, 1.0, -1.0, false), layer(Melody, MusicBox, 0.0, 0.9, 1.0, true), layer(Harmony(0), Glass, 0.3, 0.7, 0.0, true),
            layer(Arp(&[(0, 0.5), (3, 0.35), (5, 0.4)]), Guitar, 0.45, 0.7, -1.0, true), layer(Line(&[(0, 0, 8)]), Inst::Bass, 0.4, 0.7, -2.0, false),
        ],
    },
    // Something ringing, down where the streets are.
    Piece {
        name: "Drowned Bells", tonic: 261.63, scale: PHRYGIAN, bpm: 48.0, beat: 2, bar: 8, swing: 0.0, tone: 3500.0,
        motifs: &[&[(0, 7, 4), (4, 8, 4)], &[(0, 5, 6)], &[(0, 12, 2), (2, 10, 2), (4, 8, 4)], &[(0, 0, 8)]],
        form: [0, -1, 1, -1, 2, -1, 3, -1], chords: [1, 2, 1, 7, 6, 2, 1, 1], size: 3,
        layers: &[
            layer(Held, Inst::Pad, 0.0, 1.1, -1.0, false), layer(Melody, Bell, 0.0, 1.0, 0.0, true), layer(Beat(&[(5, 0.4)]), Drip, 0.35, 0.8, 0.0, true),
            layer(Line(&[(0, 0, 8)]), Inst::Bass, 0.3, 0.8, -2.0, false), layer(Arp(&[(1, 0.4), (4, 0.3)]), Glass, 0.55, 0.6, 1.0, true),
        ],
    },
];

/// Each chapter's own few notes, as steps of whatever scale is playing: they turn up in its music, and close it.
pub const CHAPTERS: [&[i8]; 7] = [&[0, 2, 1, 4], &[4, 5, 4, 2], &[0, 4, 3, 7], &[7, 5, 4, 2, 4], &[2, 4, 7, 6], &[0, 2, 4, 7, 9], &[9, 7, 4, 2, 0]];
pub fn chapter(n: u8) -> &'static [i8] { CHAPTERS[(n.max(1) as usize - 1).min(CHAPTERS.len() - 1)] }
