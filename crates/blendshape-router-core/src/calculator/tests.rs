//! The solver on the real matrices. The tests with real formulas are in blendshape-router-vrcft.
use super::*;
use crate::Parameter;
use crate::matrix::{FACE, ShapeMatrix, TONGUE};
use std::cell::Cell;

// The generator is also used by the benchmarks and names the library from the outside.
#[path = "../../testing/motion.rs"]
mod motion;
use motion::{choose, motion};

const FRAME: f64 = 1.0 / motion::FPS;

thread_local!(static WITHOUT_AVX2: Cell<bool> = const { Cell::new(false) });

/// Many computers have no AVX2, and on this one the ordinary code would never run by itself.
fn on_every_processor(test: impl Fn()) {
    for without in [false, true] {
        WITHOUT_AVX2.set(without);
        test();
    }
}

fn mesh(matrix: &'static ShapeMatrix, variables: Vec<Vec<usize>>) -> Mesh {
    let removed = vec![false; matrix.shapes.len()];
    let mut mesh = Mesh::new(MeshPlan { matrix, variables, removed, pairs: Vec::new() });
    if WITHOUT_AVX2.get() {
        mesh.solver.forget_avx2();
    }
    mesh
}
fn single(shapes: Vec<usize>) -> Vec<Vec<usize>> {
    shapes.into_iter().map(|s| vec![s]).collect()
}
/// A mesh with a random part of the outputs and the movement for it.
fn moving(
    matrix: &'static ShapeMatrix,
    share: f64,
    frames: usize,
    seed: u64,
) -> (Mesh, Vec<Vec<f64>>) {
    let rows = |frame: &motion::Frame| matrix.shapes.iter().map(|s| frame[*s as usize]).collect();
    let input = motion(frames, seed).iter().map(rows).collect();
    (mesh(matrix, single(choose(matrix.shapes.len(), share, seed))), input)
}

impl Mesh {
    fn take(&mut self, target: &[f64]) {
        std::mem::swap(&mut self.target, &mut self.last_target);
        self.target.copy_from_slice(target);
    }
    fn exact_for(&mut self, target: &[f64]) -> Vec<f64> {
        self.take(target);
        assert!(self.exact());
        self.answer.clone()
    }
    fn smooth_for(&mut self, target: &[f64], gain: f64, drift: f64) -> Vec<f64> {
        self.take(target);
        assert!(self.smooth(gain, drift));
        self.answer.clone()
    }
}

fn difference(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
}

/// A small example with an answer that was calculated by hand.
#[test]
fn a_small_example() {
    on_every_processor(|| {
        let r = [[1.0, 1.0, 3.0], [0.0, 3.0, 1.0], [0.0, 0.0, 1.0]];
        let product = |i: usize, j: usize| r.iter().map(|row| row[i] * row[j]).sum::<f64>();
        let matrix = Box::leak(Box::new(ShapeMatrix {
            shapes: Parameter::ALL[..3].to_vec(),
            products: (0..9).map(|k| product(k / 3, k % 3)).collect(),
        }));
        let [mut exact, mut smooth] = [0; 2].map(|_| mesh(matrix, single(vec![0, 1])));
        let expected = [
            ([0.1, 0.2, 0.0], [0.1, 0.2], [0.1, 0.2]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.433333, 0.286667]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.466667, 0.283333]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.5, 0.28]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.533333, 0.276667]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.566667, 0.273333]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.6, 0.27]),
            ([0.1, 0.2, 0.2], [0.633333, 0.266667], [0.633333, 0.266667]),
            ([1.0, 1.0, 1.0], [1.0, 1.0], [1.0, 1.0]),
        ];
        for (frame, (w, x, y)) in expected.iter().enumerate() {
            assert!(difference(&exact.exact_for(w), x) < 1e-6, "exact {frame}");
            assert!(
                difference(&smooth.smooth_for(w, 1.5, 2.0 * FRAME), y) < 1e-6,
                "smooth {frame}"
            );
            // In frame 7 the answer is right, but still on the moving bound.
            assert_eq!(smooth.settled, frame == 0 || frame == 8, "{frame}");
        }
    });
}

/// `v2/CheekPuffSuckRight` without its lower half: the avatar has all 85 shapes, but shows no
/// movement for the lower half.
#[test]
fn cheeks_without_a_half() {
    on_every_processor(|| {
        let [puff, suck] =
            [Parameter::CheekPuffRight, Parameter::CheekSuckRight].map(|s| FACE.row(s).unwrap());
        let error = |input: usize, off: &[usize], removed: bool| {
            let variables = (0..85).filter(|s| !off.contains(s)).collect();
            let mut mesh = mesh(&FACE, single(variables));
            let mut w = vec![0.0; 85];
            w[input] = 1.0;
            let mut target = w.clone();
            if removed {
                off.iter().for_each(|s| target[*s] = 0.0);
            }
            let x = mesh.exact_for(&target);
            let shown = |s: usize| mesh.owner[s].map_or(0.0, |v| x[v]);
            let rest: Vec<_> =
                (0..85).map(|s| if s == suck { -w[s] } else { shown(s) - w[s] }).collect();
            FACE.square(&rest).sqrt()
        };
        for (input, expected) in
            [(suck, [4.864, 4.097, 4.864, 4.097]), (puff, [0.0, 0.0, 0.0, 13.976])]
        {
            let errors = [
                error(input, &[], false),
                error(input, &[suck], false),
                error(input, &[suck], true),
                error(input, &[puff, suck], false),
            ];
            assert!(difference(&errors, &expected) < 5e-4, "{errors:?}");
        }
    });
}

/// Answers of SciPy, `lsq_linear(method="bvls", tol=1e-15)`, for generated faces.
#[test]
fn answers_match_scipy() {
    on_every_processor(|| {
        struct Reader(&'static [u8]);
        impl Reader {
            fn take<const N: usize>(&mut self) -> [u8; N] {
                let (now, later) = self.0.split_first_chunk().unwrap();
                self.0 = later;
                *now
            }
            fn size(&mut self) -> usize {
                u32::from_le_bytes(self.take()) as usize
            }
            fn double(&mut self) -> f64 {
                f64::from_le_bytes(self.take())
            }
        }
        let mut file = Reader(include_bytes!("../../tests/data/solver.bin"));
        assert_eq!(&file.take(), b"BRSR");
        let mut worst = 0.0_f64;
        for case in 0..file.size() {
            let [tongue, smooth] = file.take();
            let (gain, drift, dt) = (file.double(), file.double(), file.double());
            let (count, shapes, frames) = (file.size(), file.size(), file.size());
            let list = |file: &mut Reader| {
                let [length] = file.take();
                (0..length).map(|_| file.take::<1>()[0].into()).collect()
            };
            let variables = (0..count).map(|_| list(&mut file)).collect();
            let mut mesh = mesh(if tongue == 1 { &TONGUE } else { &FACE }, variables);
            for frame in 0..frames {
                let input = (0..shapes).map(|_| f32::from_le_bytes(file.take()).into());
                let input: Vec<f64> = input.collect();
                let expected: Vec<f64> = (0..count).map(|_| file.double()).collect();
                let answer = if smooth == 1 {
                    mesh.smooth_for(&input, gain, drift * dt)
                } else {
                    mesh.exact_for(&input)
                };
                let error = difference(&answer, &expected);
                assert!(error < 1e-10, "case {case}, frame {frame}: {error:e}");
                worst = worst.max(error);
                // The next bounds start from the same place as in SciPy.
                mesh.solver.set_x(&expected);
            }
        }
        assert!(file.0.is_empty());
        println!("largest difference {worst:e}");
    });
}

#[test]
fn smooth_outputs_stay_in_reach_and_arrive() {
    on_every_processor(|| {
        // The settings change while it runs.
        let settings = [(1.5, 2.0), (1.0, 2.0), (0.5, 0.5), (0.0, 0.1), (3.0, 10.0)];
        for (matrix, share) in [(&*FACE, 0.7), (&*FACE, 0.5), (&*TONGUE, 0.7)] {
            let (mut mesh, input) = moving(matrix, share, 600, 1);
            let mut last: Option<(Vec<f64>, &Vec<f64>)> = None;
            for (frame, w) in input.iter().enumerate() {
                let (gain, drift) = settings[frame / 40 % settings.len()];
                let x = mesh.smooth_for(w, gain, drift * FRAME);
                if let Some((last_x, last_w)) = last {
                    let reach = gain * difference(w, last_w) + drift * FRAME;
                    assert!(difference(&x, &last_x) <= reach + 1e-12, "frame {frame}");
                }
                last = Some((x, w));
            }
            // The face stops, the worker continues every 10 ms.
            let w = &input[400];
            let mut steps = 0;
            while steps == 0 || !mesh.settled {
                mesh.smooth_for(w, 1.5, 2.0 * 0.01);
                steps += 1;
                assert!(steps <= 51, "at 2 per second it takes at most 0.5 s");
            }
            let answer = mesh.answer.clone();
            assert!(difference(&answer, &mesh.exact_for(w)) < 1e-10);
        }
    });
}

/// An eyelid closes in 33 ms. The answer comes in the same frame as in `Exact`.
#[test]
fn a_blink_is_not_late() {
    on_every_processor(|| {
        for seed in 0..20 {
            let lid = FACE.row(Parameter::EyeClosedLeft).unwrap();
            let mut shapes = choose(FACE.shapes.len(), 0.7, seed);
            shapes.push(lid);
            shapes.sort_unstable();
            shapes.dedup();
            let variable = shapes.binary_search(&lid).unwrap();
            let [mut exact, mut smooth] = [0; 2].map(|_| mesh(&FACE, single(shapes.clone())));
            let face = motion(1, seed).remove(0);
            let mut w: Vec<f64> = FACE.shapes.iter().map(|s| face[*s as usize]).collect();
            for value in [0.0, 0.0, 0.5, 1.0, 1.0, 0.5, 0.0, 0.0] {
                w[lid] = value;
                let x = exact.exact_for(&w)[variable];
                let y = smooth.smooth_for(&w, 1.5, 2.0 * FRAME)[variable];
                assert!((x - y).abs() < 1e-9, "seed {seed}, {value}: {x} {y}");
            }
        }
    });
}

/// An hour at 60 frames per second. Every answer is checked with the original matrix, so it is enough
/// that no answer failed and that the last ones are as exact as those of a new solver.
#[test]
fn an_hour_without_growing_errors() {
    on_every_processor(|| {
        for (matrix, share) in [(&*FACE, 0.7), (&*TONGUE, 0.7)] {
            let (mut long, input) = moving(matrix, share, 3600, 2);
            for w in input.iter().cycle().take(216_000) {
                long.take(w);
                assert!(long.exact());
            }
            assert_eq!(long.solver.rebuilds(), 0);
            let (mut new, _) = moving(matrix, share, 1, 2);
            for w in input.iter().step_by(60) {
                assert!(difference(&long.exact_for(w), &new.exact_for(w)) < 1e-10);
            }
        }
    });
}

#[test]
fn a_damaged_table_is_made_again() {
    on_every_processor(|| {
        for matrix in [&*FACE, &*TONGUE] {
            let (mut good, input) = moving(matrix, 0.7, 60, 3);
            let (mut bad, _) = moving(matrix, 0.7, 1, 3);
            for (frame, w) in input.iter().enumerate() {
                if frame % 20 == 10 {
                    bad.solver.damage(if frame == 50 { f64::NAN } else { 1.0 + 1e-6 });
                }
                let (x, y) = (good.exact_for(w), bad.exact_for(w));
                assert!(difference(&x, &y) < 1e-10, "frame {frame}");
            }
            assert_eq!(good.solver.rebuilds(), 0);
            assert_eq!(bad.solver.rebuilds(), 3);
        }
    });
}

/// The library checks its input, so this cannot happen. But if it does, the face must survive.
#[test]
fn a_not_finite_input_gives_the_last_answer() {
    on_every_processor(|| {
        let (mut mesh, input) = moving(&FACE, 0.7, 60, 4);
        let last = mesh.exact_for(&input[30]);
        mesh.take(&vec![f64::NAN; input[0].len()]);
        assert!(!mesh.exact());
        assert_eq!(mesh.answer, last);
        let (mut new, _) = moving(&FACE, 0.7, 1, 4);
        assert!(difference(&mesh.exact_for(&input[31]), &new.exact_for(&input[31])) < 1e-10);
    });
}

#[test]
fn all_shapes_pass_without_the_solver() {
    on_every_processor(|| {
        let (mut all, input) = moving(&FACE, 1.0, 100, 6);
        assert!(all.direct);
        for w in &input {
            assert_eq!(all.exact_for(w), *w);
            assert_eq!(all.smooth_for(w, 1.0, 0.1), *w);
        }
        // The solver itself agrees.
        all.direct = false;
        for w in &input {
            assert!(difference(&all.exact_for(w), w) < 1e-10);
        }
        // A gain below 1 asks for a delay, so the answer cannot be the input.
        all.direct = true;
        all.smooth_for(&vec![0.0; input[0].len()], 0.5, 0.01);
        let late = all.smooth_for(&vec![1.0; input[0].len()], 0.5, 0.01);
        assert!(late.iter().all(|x| *x <= 0.51 + 1e-12) && late.iter().any(|x| *x > 0.5));
    });
}

/// Two ways to treat a signed output when both halves are above 0: "again" lowers the
/// smaller half and solves again, "difference" sends the difference.
#[test]
#[ignore = "a measurement, run with --release"]
fn signed_outputs() {
    let signed = [
        ("JawRight", "JawLeft"),
        ("JawForward", "JawBackward"),
        ("CheekPuffLeft", "CheekSuckLeft"),
        ("CheekPuffRight", "CheekSuckRight"),
        ("MouthUpperRight", "MouthUpperLeft"),
        ("MouthLowerRight", "MouthLowerLeft"),
        ("MouthCornerPullLeft", "MouthFrownLeft"),
        ("MouthCornerPullRight", "MouthFrownRight"),
        ("MouthTightenerLeft", "MouthStretchLeft"),
        ("MouthTightenerRight", "MouthStretchRight"),
    ];
    let row = |name: &str| FACE.shapes.iter().position(|s| format!("{s:?}") == name).unwrap();
    let signed = signed.map(|(a, b)| [row(a), row(b)]);
    for share in [1.0, 0.7] {
        for (smooth, again) in [(false, true), (false, false), (true, true), (true, false)] {
            let (mut error, mut abrupt, mut frames, mut both) = (0.0, 0, 0, 0);
            for seed in 0..12 {
                let others = (0..85).filter(|s| !signed.concat().contains(s)).collect::<Vec<_>>();
                let chosen = choose(others.len(), share, seed).into_iter().map(|k| others[k]);
                let mut variables = single(signed.concat());
                variables.extend(chosen.map(|s| vec![s]));
                let mut mesh = mesh(&FACE, variables);
                mesh.direct = false;
                let mut last: Option<(Vec<f64>, Vec<f64>)> = None;
                for frame in motion(600, 100 + seed) {
                    let w: Vec<f64> = FACE.shapes.iter().map(|s| frame[*s as usize]).collect();
                    if smooth {
                        mesh.smooth_for(&w, 1.5, 2.0 * FRAME);
                    } else {
                        mesh.exact_for(&w);
                    }
                    let mut held = [false; 10];
                    loop {
                        let x = mesh.solver.x().to_vec();
                        let wrong = |k: usize| x[2 * k] > 0.0 && x[2 * k + 1] > 0.0 && !held[k];
                        let list: Vec<_> = (0..10).filter(|k| wrong(*k)).collect();
                        both += usize::from(!list.is_empty() && held == [false; 10]);
                        if !again || list.is_empty() {
                            break;
                        }
                        for k in list {
                            held[k] = true;
                            mesh.solver.hold_low(2 * k + usize::from(x[2 * k + 1] < x[2 * k]));
                        }
                        mesh.solver.solve().unwrap();
                    }
                    let mut x = mesh.solver.x().to_vec();
                    let mut rest: Vec<f64> = w.iter().map(|w| -w).collect();
                    // One number for a pair: the avatar shows only the larger half.
                    for pair in x[..20].as_chunks_mut::<2>().0 {
                        let value = pair[0] - pair[1];
                        *pair = [value.max(0.0), (-value).max(0.0)];
                    }
                    mesh.plan.variables.iter().zip(&x).for_each(|(s, x)| rest[s[0]] += x);
                    error += FACE.square(&rest) / 11657.0;
                    for pair in x[..20].as_chunks_mut::<2>().0 {
                        *pair = [pair[0] - pair[1], 0.0];
                    }
                    if let Some((last_x, last_w)) = &last {
                        let (dx, dw) = (difference(&x, last_x), difference(&w, last_w));
                        abrupt += usize::from(dx > 0.2 && dx > 2.0 * dw);
                    }
                    last = Some((x, w));
                    frames += 1;
                }
            }
            println!(
                "{:.0}% of the others, smooth {smooth}, {}: error {:.0} um, abrupt {:.2}%, both halves in {:.0}% of frames",
                share * 100.0,
                if again { "again" } else { "difference" },
                (error / frames as f64).sqrt() * 1e4,
                100.0 * abrupt as f64 / frames as f64,
                100.0 * both as f64 / frames as f64,
            );
        }
    }
}
