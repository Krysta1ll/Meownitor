//! Where the joints are, for everything the cats do.
#![allow(clippy::approx_constant)] // 3.14 is a direction drawn by eye and must stay what it was

use std::f64::consts::PI;

/// Across and up (negative), in cells.
pub type Joint = [f64; 2];

/// The joints of a cat. Of a pair of legs the near one comes first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub hip: Joint,
    pub chest: Joint,
    pub head: Joint,
    /// The front paws; the second one carries things.
    pub front: [Joint; 2],
    pub hind: [Joint; 2],
    /// The direction at the root, the bend at each joint, the length between two joints.
    pub tail: [f64; 3],
    /// The whole cat, turned.
    pub rot: f64,
    /// The head alone, turned.
    pub tilt: f64,
    /// Above a half the ears lie back.
    pub ear: f64,
    /// Above a half the eyes look up.
    pub up: f64,
    /// How high the back is arched; 0 for a straight back.
    pub arch: f64,
}

impl Pose {
    /// On the way from `a` to `b`. An arch is only blended with another arch: a straight back takes it at once.
    #[must_use]
    pub fn mix(a: &Self, b: &Self, k: f64) -> Self {
        if k <= 0.0 {
            return *a;
        }
        if k >= 1.0 {
            return *b;
        }
        let f = |a: f64, b: f64| a + (b - a) * k;
        let j = |a: Joint, b: Joint| [f(a[0], b[0]), f(a[1], b[1])];
        Self {
            hip: j(a.hip, b.hip),
            chest: j(a.chest, b.chest),
            head: j(a.head, b.head),
            front: [j(a.front[0], b.front[0]), j(a.front[1], b.front[1])],
            hind: [j(a.hind[0], b.hind[0]), j(a.hind[1], b.hind[1])],
            tail: [f(a.tail[0], b.tail[0]), f(a.tail[1], b.tail[1]), f(a.tail[2], b.tail[2])],
            rot: f(a.rot, b.rot),
            tilt: f(a.tilt, b.tilt),
            ear: f(a.ear, b.ear),
            up: f(a.up, b.up),
            arch: if a.arch == 0.0 || b.arch == 0.0 { b.arch } else { f(a.arch, b.arch) },
        }
    }
}

named! {
    Act {
        Sit "sit",
        /// Peeking over the edge of a box, paws on the rim.
        Ride "ride",
        /// Feet braced, hand over hand on the yarn. The line leaves from the front paws.
        Pull "pull",
        /// Pulled off its feet like a flag; only the front paws hold.
        Flag "flag",
        /// Nothing weighs anything: limbs out, paddling a little.
        Float "float",
        /// Flat out down a tunnel, front paws first.
        Glide "glide",
        /// Stretched out flat, to swim along the gap between two rows of keys: 14 cells high with a snug helmet.
        Skim "skim",
        Point "point",
        /// Down in the box with the ears back while the air roars.
        Brace "brace",
        Ball "ball",
        Gaze "gaze",
        Walk "walk",
        /// On its back in the sun, paws in the air.
        Bask "bask",
        Stand "stand",
        Run "run",
        Sneak "sneak",
        /// Crouch, wiggle, leap, land.
        Pounce "pounce",
        /// Up on the back legs.
        Dance "dance",
        Cheer "cheer",
        Bow "bow",
        Wave "wave",
        Clap "clap",
        Wash "wash",
        /// The long stretch, front paws out and the back end up.
        Stretch "stretch",
        Knead "knead",
        Loaf "loaf",
        Type "type",
        Shake "shake",
        Read "read",
        Push "push",
        /// Carrying something up front, on the move.
        Carry "carry",
        /// Holding on to an edge: (0, 0) is the edge and the cat hangs below it.
        Hang "hang",
        /// Weightless, head over heels.
        Tumble "tumble",
        Paddle "paddle",
        Sleep "sleep",
        /// Offended: long as a loaf of bread, up on the toes, going sideways and never looking away.
        Sidle "sidle",
    }
}

type Pair = [Joint; 2];
// Hip and chest, sitting and on all fours; the paws of each pair on the ground.
const SIT: Pair = [[-5.5, -4.7], [3.0, -5.2]];
const UP: Pair = [[-6.0, -5.6], [3.0, -5.8]];
const SIT_FRONT: Pair = [[2.0, -0.6], [5.5, -0.6]];
const SIT_HIND: Pair = [[-2.0, -0.6], [-5.5, -0.6]];
const UP_FRONT: Pair = [[5.0, -0.6], [3.0, -0.6]];
const UP_HIND: Pair = [[-4.0, -0.6], [-7.0, -0.6]];

fn pose([hip, chest]: Pair, head: Joint, front: Pair, hind: Pair, tail: [f64; 3]) -> Pose {
    Pose { hip, chest, head, front, hind, tail, rot: 0.0, tilt: 0.0, ear: 0.0, up: 0.0, arch: 0.0 }
}

impl Act {
    /// The cat `t` seconds into it. All but [`Act::Pounce`] and [`Act::Tumble`] sway around one place.
    #[must_use]
    pub fn pose(self, t: f32) -> Pose {
        let t = f64::from(t);
        let s = f64::sin;
        // A paw that steps: round `x`, lifted by up to `lift`, `k` into the round.
        let step = |q: f64, wide: f64, lift: f64, k: f64, x: f64| [x + wide * (q + k).cos(), -0.6 - (lift * s(q + k)).max(0.0)];
        match self {
            Self::Sit => pose(SIT, [5.0, -11.4], SIT_FRONT, SIT_HIND, [3.0, 0.42 + 0.08 * s(t * 1.3), 2.7]),
            Self::Ride => pose(
                [[-5.0, -5.0], [3.0, -6.0]],
                [4.0, -13.0 + 0.5 * s(t * 1.6)],
                [[0.0, -8.0], [8.5, -8.0]],
                SIT_HIND,
                [3.2, 0.4 + 0.12 * s(t * 1.1), 2.8],
            ),
            Self::Pull => {
                let (a, w) = (2.4 * s(t * 7.0), 0.8 * s(t * 14.0));
                let p = pose(
                    [[-6.0 + w, -5.0], [0.0 + w, -9.0]],
                    [-1.0 + w, -16.0],
                    [[8.0 + a, -11.0 - a * 0.4], [8.0 - a, -11.0 + a * 0.4]],
                    [[1.0, -1.0], [-4.0, -1.0]],
                    [3.3, -0.2 + 0.2 * s(t * 9.0), 2.9],
                );
                Pose { tilt: -0.2, ear: 1.0, ..p }
            }
            Self::Flag => {
                let p = pose(
                    [[14.0, -10.0 + 1.5 * s(t * 8.0)], [6.0, -9.0 + 0.6 * s(t * 8.0 + 0.8)]],
                    [0.0, -13.0],
                    [[-6.0, -5.0], [-5.0, -3.5]],
                    [[20.0, -12.0 + 2.4 * s(t * 9.0 - 0.6)], [20.0, -8.0 + 2.4 * s(t * 9.0 - 1.2)]],
                    [0.0, 0.22 * s(t * 10.0 - 1.0), 3.0],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Float => pose(
                [[-6.0, -5.5], [2.0, -6.5]],
                [6.0, -11.5],
                [[8.0 + s(t * 1.9), -1.5 + s(t * 1.5)], [12.0, -4.0 + 1.4 * s(t * 1.7 + 1.0)]],
                [[-5.0 + s(t * 1.4), 0.5], [-10.5, -1.0 + 1.3 * s(t * 1.6 + 2.0)]],
                [3.5, 0.26 * s(t * 0.9), 2.9],
            ),
            Self::Glide => {
                let p = pose(
                    [[-8.0, -5.5 + 0.6 * s(t * 5.0)], [1.0, -6.0]],
                    [5.0, -10.0],
                    [[14.0, -5.0 + 0.5 * s(t * 6.0)], [13.0, -2.5]],
                    [[-15.0, -5.0 + 1.2 * s(t * 7.0)], [-14.0, -2.5 + 1.2 * s(t * 7.0 + 1.0)]],
                    [3.2, 0.14 * s(t * 8.0), 3.1],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Skim => pose(
                [[-9.0, -6.0], [0.0, -6.2 + 0.3 * s(t * 2.0)]],
                [7.0, -7.0],
                [[14.5 + s(t * 3.0), -4.5], [13.0 - s(t * 3.0), -3.0]],
                [[-16.0 + s(t * 3.0 + 1.0), -4.5], [-14.5 - s(t * 3.0 + 1.0), -3.0]],
                [3.14, 0.05 * s(t * 2.4), 3.0],
            ),
            Self::Point => {
                let front = [[1.5, -0.6], [14.0, -12.5 + 0.8 * s(t * 4.0)]];
                Pose { up: 1.0, ..pose(SIT, [4.0, -12.0], front, SIT_HIND, [2.9, 0.42 + 0.16 * s(t * 2.4), 2.8]) }
            }
            Self::Brace => {
                let head = [4.0 + 0.5 * s(t * 31.0), -11.5 + 0.5 * s(t * 27.0)];
                Pose { ear: 1.0, ..pose([[-5.0, -4.0], [3.0, -5.0]], head, [[-1.0, -8.0], [9.0, -8.0]], SIT_HIND, [2.6, 0.5, 2.6]) }
            }
            Self::Ball => {
                pose([[-3.0, -5.0], [2.0, -5.0]], [3.0, -8.5], [[6.0, -2.0], [3.0, -1.0]], [[-1.0, -1.0], [-4.0, -1.0]], [2.4, -0.7, 2.4])
            }
            Self::Gaze => {
                let head = [4.0, -12.0 + 0.4 * s(t * 1.2)];
                Pose { up: 1.0, ..pose(SIT, head, SIT_FRONT, SIT_HIND, [3.1, 0.36 + 0.08 * s(t), 2.7]) }
            }
            Self::Walk => {
                let q = t * 7.0;
                let leg = |k, x| step(q, 2.2, 1.7, k, x);
                pose(
                    UP,
                    [6.0, -11.5 + 0.5 * s(q * 2.0 + 1.0)],
                    [leg(0.0, 5.0), leg(3.14, 5.0)],
                    [leg(4.1, -6.0), leg(0.96, -6.0)],
                    [4.0, 0.24 + 0.1 * s(q * 0.5), 2.7],
                )
            }
            Self::Bask => {
                let p = pose(
                    [[-6.0, -4.2], [3.0, -4.4 - 0.4 * s(t * 1.5)]],
                    [10.0, -5.0],
                    [[2.0, -10.0 + 0.6 * s(t * 1.5)], [6.0, -9.5]],
                    [[-5.0, -9.5], [-9.0, -8.0]],
                    [3.2, -0.1 + 0.08 * s(t * 0.8), 2.7],
                );
                Pose { tilt: 0.5, ..p }
            }
            Self::Stand => pose(UP, [6.0, -11.5 + 0.3 * s(t * 1.5)], UP_FRONT, UP_HIND, [3.9, 0.22 + 0.1 * s(t * 1.2), 2.7]),
            Self::Run => {
                let q = t * 13.0;
                let (e, hop) = (s(q), 1.2 * s(q / 2.0 + 0.4).abs());
                let p = pose(
                    [[-6.5 - e, -6.4 - hop], [3.0 + e, -6.4 - hop]],
                    [7.0 + e, -11.8 - hop],
                    [[5.0 + 6.0 * e, -1.6 - hop - e], [7.0 + 6.0 * s(q - 0.5), -1.2 - hop]],
                    [[-5.0 - 5.0 * e, -1.4 - hop - e], [-7.0 - 5.0 * s(q - 0.5), -1.0 - hop]],
                    [3.3, 0.12 * s(q), 2.9],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Sneak => {
                let leg = |k, x| step(t * 3.0, 2.0, 1.4, k, x);
                pose(
                    [[-6.0, -4.8], [3.0, -4.0]],
                    [8.0, -7.6],
                    [leg(0.0, 6.0), leg(3.14, 6.0)],
                    [leg(4.1, -6.0), leg(0.96, -6.0)],
                    [3.4, 0.1 * s(t * 2.0), 2.8],
                )
            }
            Self::Pounce => {
                let q = t % 2.4 / 2.4;
                let air = s(((q - 0.5) / 0.3).clamp(0.0, 1.0) * PI) * 11.0;
                let w = if q < 0.5 { 0.9 * s(t * 24.0) } else { 0.0 };
                let [a, b, c, d] = if q > 0.5 && q < 0.8 { [12.0, 10.0, -11.0, -12.0] } else { [6.0, 4.0, -4.0, -6.5] };
                let p = pose(
                    [[-6.0 + w, -5.6 - air], [3.0, -4.2 - air * 1.1]],
                    [8.0, -8.4 - air * 1.1],
                    [[a, -0.6 - air], [b, -0.6 - air * 0.9]],
                    [[c, -0.6 - air * 0.7], [d, -0.6 - air * 0.6]],
                    [3.6, 0.2 + 0.1 * s(t * 9.0), 2.8],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Dance => {
                let q = t * 6.0;
                let (w, b) = (1.6 * s(q), s(q).abs());
                pose(
                    [[-0.5 - w * 0.4, -5.4 - b], [w * 0.5, -10.0 - b]],
                    [w, -16.4 - b],
                    [[7.0 + w, -10.0 - 5.0 * s(q).max(0.0)], [-6.0 + w, -10.0 - 5.0 * (-s(q)).max(0.0)]],
                    [[2.6, -0.6 - (1.5 * s(q)).max(0.0)], [-3.0, -0.6 - (-1.5 * s(q)).max(0.0)]],
                    [3.4, 0.3 * s(q), 2.6],
                )
            }
            Self::Cheer => {
                let b = 3.0 * s(t * 5.0).abs();
                pose(
                    [[-0.5, -5.4 - b], [0.0, -10.0 - b]],
                    [0.5, -16.0 - b],
                    [[7.5, -19.0 - b + s(t * 10.0)], [-7.0, -19.0 - b - s(t * 10.0)]],
                    [[2.6, -0.6 - b], [-3.0, -0.6 - b]],
                    [3.5, 0.25 * s(t * 5.0), 2.6],
                )
            }
            Self::Bow => {
                let hind = [[2.6, -0.6], [-3.0, -0.6]];
                let tall = pose([[-1.0, -5.4], [0.0, -10.0]], [0.5, -16.4], [[4.0, -8.4], [2.5, -8.0]], hind, [3.4, 0.2, 2.5]);
                let low = pose([[-2.0, -5.6], [2.6, -8.8]], [7.0, -13.0], [[6.4, -6.0], [5.0, -6.0]], hind, [3.2, 0.2, 2.5]);
                Pose::mix(&tall, &low, 0.5 - 0.5 * (t * 2.0).cos())
            }
            Self::Wave => {
                let front = [[2.0, -0.6], [12.0 + 1.8 * s(t * 8.0), -14.5]];
                pose(SIT, [4.4, -12.0 + 0.3 * s(t * 4.0)], front, SIT_HIND, [2.9, 0.4 + 0.14 * s(t * 4.0), 2.8])
            }
            Self::Clap => {
                let g = 1.6 * s(t * 8.0).abs();
                let front = [[9.5, -7.0 - g], [9.5, -7.0 + g * 0.6]];
                pose(SIT, [4.2, -12.0], front, SIT_HIND, [2.9, 0.42 + 0.12 * s(t * 4.0), 2.8])
            }
            Self::Wash => {
                let front = [[2.0, -0.6], [9.0 + 0.5 * s(t * 6.0), -9.0 + 1.6 * s(t * 6.0)]];
                Pose { tilt: 0.12, ..pose(SIT, [5.0, -11.0 + 0.5 * s(t * 6.0)], front, SIT_HIND, [3.0, 0.4, 2.7]) }
            }
            Self::Stretch => {
                let up = pose(UP, [6.0, -11.5], UP_FRONT, UP_HIND, [3.9, 0.24, 2.7]);
                let long = pose(
                    [[-5.5, -8.4], [2.4, -4.4]],
                    [6.5, -7.6],
                    [[12.5, -0.6], [10.5, -0.6]],
                    [[-4.4, -0.6], [-7.0, -0.6]],
                    [4.5, 0.12 + 0.1 * s(t * 5.0), 3.0],
                );
                Pose::mix(&up, &long, 0.5 - 0.9 * (t * 1.4).cos())
            }
            Self::Knead => {
                let front = [[6.0, -0.6 - (2.2 * s(t * 5.0)).max(0.0)], [3.6, -0.6 - (-2.2 * s(t * 5.0)).max(0.0)]];
                pose(UP, [5.6, -11.0 + 0.3 * s(t * 5.0)], front, UP_HIND, [3.6, 0.3 + 0.1 * s(t * 2.0), 2.7])
            }
            Self::Loaf => {
                let b = s(t * 1.4);
                pose(
                    [[-4.2, -4.7 - 0.2 * b], [3.0, -4.8 - 0.2 * b]],
                    [5.4, -10.4 - 0.3 * b],
                    [[3.0, -2.0], [2.0, -2.0]],
                    [[-2.0, -2.0], [-4.0, -2.0]],
                    [0.35, -0.12, 2.2],
                )
            }
            Self::Type => {
                let front = [[8.5, -1.4 - (2.6 * s(t * 15.0)).max(0.0)], [6.0, -1.4 - (-2.6 * s(t * 15.0)).max(0.0)]];
                pose(SIT, [5.0, -11.2 + 0.3 * s(t * 9.0)], front, SIT_HIND, [3.0, 0.42 + 0.1 * s(t * 2.0), 2.7])
            }
            Self::Shake => {
                let w = 1.3 * s(t * 30.0);
                let body = [[-6.0 - w * 0.5, -5.6], [3.0 + w * 0.5, -5.8]];
                Pose { ear: 1.0, ..pose(body, [6.0 + w, -11.5], UP_FRONT, UP_HIND, [3.8, 0.3 * s(t * 30.0), 2.6]) }
            }
            Self::Read => {
                let front = [[8.0, -4.6], [10.0, -5.0]];
                pose(SIT, [4.6, -10.8 + 0.2 * s(t * 1.2)], front, SIT_HIND, [3.0, 0.42 + 0.08 * s(t * 1.1), 2.7])
            }
            Self::Push => {
                let leg = |k, x| step(t * 5.0, 2.0, 1.5, k, x);
                let p = pose(
                    [[-5.5, -5.0], [2.6, -7.0]],
                    [5.0, -13.0],
                    [[10.5, -8.0], [10.5, -5.0]],
                    [leg(0.0, -3.0), leg(3.14, -6.0)],
                    [3.4, 0.24, 2.7],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Carry => {
                let mut p = Self::Walk.pose(t as f32);
                p.front[1] = [10.5, -8.0 + 0.4 * s(t * 7.0)];
                p
            }
            Self::Hang => {
                let w = s(t * 2.0);
                let p = pose(
                    [[1.0 + 2.4 * w, 14.5], [3.0 + w, 8.0]],
                    [4.6 + 0.5 * w, 3.6],
                    [[8.4, 0.0], [1.0, 0.0]],
                    [[0.0 + 4.0 * w, 20.0], [3.0 + 4.0 * w, 20.4]],
                    [1.9 + 0.3 * w, 0.12 * w, 2.7],
                );
                Pose { ear: 1.0, ..p }
            }
            Self::Tumble => {
                let p = pose(
                    [[-4.0, -5.0], [2.4, -5.6]],
                    [5.0, -10.6],
                    [[6.6, -3.0], [4.0, -1.0]],
                    [[-2.0, -0.4], [-6.0, -1.4]],
                    [2.8, -0.5, 2.5],
                );
                Pose { rot: t * 1.6, ..p }
            }
            Self::Paddle => {
                let c = |k: f64, x: f64, y: f64| [x + 2.6 * (t * 5.0 + k).cos(), y + 1.8 * s(t * 5.0 + k)];
                pose(
                    [[-6.0, -5.4], [2.4, -6.0]],
                    [6.4, -11.0],
                    [c(0.0, 8.0, -3.0), c(3.1, 9.0, -3.0)],
                    [c(1.6, -7.0, -1.6), c(4.7, -8.0, -1.6)],
                    [3.5, 0.2 * s(t * 2.0), 2.9],
                )
            }
            Self::Sleep => pose(
                [[-4.5, -4.5], [3.5, -4.6 - 0.4 * s(t * 1.4)]],
                [5.0, -6.8],
                [[8.0, -0.8], [5.0, -0.8]],
                [[0.0, -0.8], [-4.0, -0.8]],
                [0.9, -0.45, 2.6],
            ),
            Self::Sidle => {
                let q = t * 6.0;
                let leg = |k, x| step(q, 1.3, 1.6, k, x);
                let p = pose(
                    [[-12.0, -7.4], [6.0, -7.2]],
                    [11.0, -11.6 + 0.3 * s(q)],
                    [leg(0.0, 12.5), leg(3.14, 7.0)],
                    [leg(1.6, -10.0), leg(4.7, -15.5)],
                    [3.7, 0.62 + 0.04 * s(q), 2.9],
                );
                Pose { arch: 3.4, ..p }
            }
        }
    }
}
