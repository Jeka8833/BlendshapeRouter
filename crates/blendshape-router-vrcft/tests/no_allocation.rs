//! A frame must not allocate memory.
use blendshape_router_core::internal::{Calculator, InputState, Selected};
use blendshape_router_core::{
    Chain, ConnectionConfig, Curve, NoiseFilter, OneEuro, OutputId, Parameter, RotationOneEuro,
    SolverMode, Timestamp,
};
use blendshape_router_vrcft::VrchatOutput;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });

struct Counter;

// SAFETY: everything is passed to the allocator of the system.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.set(COUNT.get() + 1);
        // SAFETY: the same requirements.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the same requirements.
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counter = Counter;

#[test]
fn frames_do_not_allocate() {
    let formulas = VrchatOutput::formulas();
    let mut random = StdRng::seed_from_u64(1);
    for mode in [SolverMode::Exact, SolverMode::Smooth, SolverMode::Graph] {
        // All outputs, and only the composite ones: then the solver has much to do.
        for first in [1000, 1088] {
            let numbers = formulas.outputs().iter().map(|o| o.number).filter(|n| *n >= first);
            let selected: Vec<_> = numbers
                .map(|n| Selected { output: OutputId::new(n), value: true, binary: true })
                .collect();
            let config = ConnectionConfig::new().with_mode(mode);
            let mut calculator = Calculator::new(formulas, &selected, &config).unwrap();
            let mut state = InputState::default();
            let source = state.add_source(&Parameter::ALL).unwrap();
            let curve = Curve::new(&[(0.0, 0.0), (0.4, 0.2), (1.0, 1.0)]).unwrap();
            let numbers = Chain::new()
                .number(curve)
                .number(NoiseFilter::new(0.1).unwrap())
                .number(OneEuro::new(1.0, 1.0, 1.0).unwrap());
            let turns = Chain::new().rotation(RotationOneEuro::new(1.0, 1.0, 1.0).unwrap());
            state.set_chain(&Parameter::ALL[..103], numbers).unwrap();
            state.set_chain(&Parameter::ALL[103..], turns).unwrap();
            let mut values = vec![0.0; 103 + 12];
            values[106] = 1.0;
            values[110] = 1.0;
            values[114] = 1.0;
            for frame in 0..200 {
                values[..98].iter_mut().for_each(|v| *v = random.random());
                let before = COUNT.get();
                state.submit(source, Timestamp::from_nanos(frame * 16_000_000), &values).unwrap();
                calculator.calculate(state.inputs(), Timestamp::from_nanos(frame * 16_000_000));
                assert_eq!(COUNT.get(), before, "{mode:?}, frame {frame}");
            }
            assert_eq!(calculator.failures(), 0);
        }
    }
}
