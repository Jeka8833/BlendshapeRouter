//! A game that is not real, to try the examples without VRChat: `cargo run -p examples --bin fake_game`.
//! Prints its OSC and OSCQuery addresses and then every new value.
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;

#[allow(dead_code, reason = "the tests use the rest")]
#[path = "../../../../crates/blendshape-router-vrcft/testing/game.rs"]
mod game;

fn main() {
    let name = std::env::args().nth(1).unwrap_or("VRChat-Client-test".into());
    let game = game::FakeGame::new();
    game.wear(
        "avtr_test",
        &["v2/JawOpen", "v2/EyeLeftX", "v2/SmileSadLeft", "v2/CheekPuffSuckRight"],
    );
    game.add("Hat", "T", 3, json!([false]));
    game.accepts.store(true, std::sync::atomic::Ordering::SeqCst);
    game.announce(&name);
    println!("{} {}", game.osc, game.http);
    let mut last = HashMap::new();
    loop {
        for (address, values) in std::mem::take(&mut *game.received.lock().unwrap()) {
            if last.insert(address.clone(), values.clone()) != Some(values.clone()) {
                println!("{address} {values:?}");
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
