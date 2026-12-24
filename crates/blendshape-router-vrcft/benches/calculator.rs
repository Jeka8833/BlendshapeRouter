//! Speed of one frame for VRChat, without network: `cargo bench -p blendshape-router-vrcft`.
//!
//! First p50 and p99 over the frames of generated movement, then criterion for single functions. The
//! lines "without AVX2" show the code that runs on older processors.
use blendshape_router_core::internal::{Calculator, InputState, Selected};
use blendshape_router_core::{
    Calibration, Chain, ConnectionConfig, NoiseFilter, OneEuro, OutputId, Parameter, SolverMode,
    Timestamp,
};
use blendshape_router_vrcft::VrchatOutput::{self, *};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Instant;

#[path = "../../blendshape-router-core/testing/motion.rs"]
mod motion;

/// Outputs of a usual avatar with composite and signed parameters.
const USUAL: &[VrchatOutput] = &[
    V2EyeLeftX,
    V2EyeRightX,
    V2EyeLeftY,
    V2EyeRightY,
    V2EyeLidLeft,
    V2EyeLidRight,
    V2EyeSquintLeft,
    V2EyeSquintRight,
    V2BrowExpressionLeft,
    V2BrowExpressionRight,
    V2JawOpen,
    V2JawX,
    V2JawForward,
    V2MouthClosed,
    V2MouthUpperUp,
    V2MouthLowerDown,
    V2SmileSadLeft,
    V2SmileSadRight,
    V2MouthStretchLeft,
    V2MouthStretchRight,
    V2LipPucker,
    V2LipFunnel,
    V2LipSuckUpper,
    V2LipSuckLower,
    V2CheekPuffSuckLeft,
    V2CheekPuffSuckRight,
    V2CheekSquint,
    V2NoseSneer,
    V2MouthX,
    V2MouthRaiserLower,
    V2MouthRaiserUpper,
    V2MouthPress,
    V2MouthTightener,
    V2TongueOut,
    V2TongueX,
    V2TongueY,
    V2TongueRoll,
];

fn avatars() -> Vec<(&'static str, Vec<OutputId>)> {
    let part = |share, shapes| {
        let chosen = motion::choose(shapes, share, 1).into_iter();
        chosen.map(|k| OutputId::new(1000 + k as i32)).collect::<Vec<_>>()
    };
    let lids = [V2EyeOpenLeft.into(), V2EyeOpenRight.into()];
    let tongue = (1074..1084).map(OutputId::new).collect();
    vec![
        ("usual avatar", USUAL.iter().map(|o| (*o).into()).collect()),
        ("70% of the shapes", [part(0.7, 88), lids.to_vec()].concat()),
        ("tongue, 10 of 12", tongue),
        (
            "every output",
            VrchatOutput::formulas().outputs().iter().map(|o| OutputId::new(o.number)).collect(),
        ),
    ]
}

fn calculator(outputs: &[OutputId], mode: SolverMode) -> Calculator {
    let selected: Vec<_> =
        outputs.iter().map(|o| Selected { output: *o, value: true, binary: true }).collect();
    let config = ConnectionConfig::new().with_mode(mode);
    Calculator::new(VrchatOutput::formulas(), &selected, &config).unwrap()
}

/// The frames as an application gives them.
fn frames(count: usize) -> Vec<Vec<f32>> {
    let shapes = |f: &motion::Frame| f.iter().map(|v| *v as f32).collect();
    motion::motion(count, 7).iter().map(shapes).collect()
}

fn percentiles(_: &mut Criterion) {
    let frames = frames(3000);
    let time = |frame: usize| Timestamp::from_nanos(frame as i64 * 1_000_000_000 / 60);
    println!("\n| Outputs | Mode | mean, us | p50 | p99 |\n|---|---|---|---|---|");
    let print = |name: &str, mode: &str, run: &mut dyn FnMut() -> Vec<f64>| {
        // The fastest of several runs of every frame: without interruptions by the system.
        let mut best = run();
        for _ in 0..4 {
            best.iter_mut().zip(run()).for_each(|(best, new)| *best = best.min(new));
        }
        best.sort_by(f64::total_cmp);
        let mean = best.iter().sum::<f64>() / best.len() as f64;
        let (p50, p99) = (best[best.len() / 2], best[best.len() * 99 / 100]);
        println!("| {name} | {mode} | {mean:.2} | {p50:.2} | {p99:.2} |");
    };
    let measure = |body: &mut dyn FnMut()| {
        let start = Instant::now();
        body();
        start.elapsed().as_secs_f64() * 1e6
    };
    let filters = Chain::new()
        .number(Calibration::new(0.0, 0.05, 0.9).unwrap())
        .number(NoiseFilter::new(0.02).unwrap())
        .number(OneEuro::new(4.0, 15.0, 1.0).unwrap());
    for (name, chain) in [("input of 98 shapes", Chain::new()), ("the same, 3 steps each", filters)]
    {
        print(name, "", &mut || {
            let mut state = InputState::default();
            let source = state.add_source(&Parameter::ALL[..98]).unwrap();
            state.set_chain(&Parameter::ALL[..98], chain.clone()).unwrap();
            let mut submit = |(k, f): (usize, &Vec<f32>)| {
                measure(&mut || state.submit(source, time(k), black_box(f)).unwrap())
            };
            frames.iter().enumerate().map(&mut submit).collect()
        });
    }
    for (name, outputs) in avatars() {
        for (mode, avx2) in [
            (SolverMode::Exact, true),
            (SolverMode::Smooth, true),
            (SolverMode::Smooth, false),
            (SolverMode::Graph, true),
        ] {
            let label = format!("{mode:?}{}", if avx2 { "" } else { ", without AVX2" });
            print(name, &label, &mut || {
                let mut state = InputState::default();
                let source = state.add_source(&Parameter::ALL[..98]).unwrap();
                let mut calculator = calculator(&outputs, mode);
                if !avx2 {
                    calculator.forget_avx2();
                }
                let mut frame = |(k, f): (usize, &Vec<f32>)| {
                    state.submit(source, time(k), f).unwrap();
                    measure(&mut || calculator.calculate(black_box(state.inputs()), time(k)))
                };
                let result = frames.iter().enumerate().map(&mut frame).collect();
                assert_eq!(calculator.failures(), 0);
                result
            });
        }
    }
    println!();
}

fn functions(criterion: &mut Criterion) {
    for (name, outputs) in avatars() {
        criterion.bench_function(&format!("new avatar: {name}"), |b| {
            b.iter(|| calculator(black_box(&outputs), SolverMode::Smooth));
        });
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(20).measurement_time(std::time::Duration::from_secs(2));
    targets = percentiles, functions
}
criterion_main!(benches);
