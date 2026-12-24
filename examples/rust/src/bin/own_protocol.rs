//! An own protocol and an own filter, without changing the library. The program sends lines like `mouth_open=0.500;smile=1.000` over UDP and
//! reads them back.
use blendshape_router_core::{
    Chain, ConnectionConfig, Delivery, Error, ErrorCode, Packet, Parameter, Protocol, ProtocolId,
    Result, Router, Setup, SolverMode, Step, Timestamp,
};
use std::fmt::Write;
use std::net::UdpSocket;
use std::time::Duration;

// `MyOutput`, made by build.rs from formulas/my_protocol.toml.
include!(concat!(env!("OUT_DIR"), "/my_protocol.rs"));

/// Encodes and sends. Only the thread of the connection calls it, so it can own the socket.
struct TextProtocol {
    socket: UdpSocket,
}

impl Protocol for TextProtocol {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        let mut text = String::new();
        // An output with several numbers, here the head, takes several places in a row.
        for values in packet.values().chunk_by(|a, b| a.0 == b.0) {
            let Some(info) = MyOutput::formulas().info(values[0].0) else { continue };
            let numbers: Vec<_> = values.iter().map(|v| format!("{:.3}", v.1)).collect();
            let _ = write!(text, "{}={};", info.name, numbers.join(","));
        }
        // After an error the library tries again and tells the application once.
        let sent = self.socket.send(text.as_bytes());
        sent.map(|_| ()).map_err(|e| Error::new(ErrorCode::Network, e.to_string()))
    }
}

/// A filter: moves half of the way to the new value.
#[derive(Clone, Default)]
struct Half(Option<f64>);

impl Step<f64> for Half {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        let last = self.0.unwrap_or(value);
        *self.0.insert((last + value) / 2.0)
    }
    fn reset(&mut self) {
        self.0 = None; // the next value must pass unchanged
    }
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // The other program.
    let receiver = UdpSocket::bind("127.0.0.1:0")?;
    receiver.set_read_timeout(Some(Duration::from_secs(1)))?;
    let address = receiver.local_addr()?;

    let router = Router::new();
    router.set_chain(&[Parameter::JawOpen], Chain::new().number(Half::default()))?;
    let face = router.add_source(&[Parameter::JawOpen, Parameter::MouthCornerPullLeft])?;
    router.submit(face, &[0.0, 0.0])?;

    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.connect(address)?;
    // Numbers of own protocols and outputs start at 1000 and 10000.
    let setup = Setup::new(ProtocolId::new(1000), address, Delivery::Snapshot)
        .with_name("my program")
        .with_formulas(MyOutput::formulas())
        .with_config(ConnectionConfig::new().with_mode(SolverMode::Graph));
    let connection = router.add_connection(setup, Box::new(TextProtocol { socket }))?;
    assert_eq!(router.outputs(connection)?.len(), 4);

    // The mouth goes from 0 to 1, the filter lets half of it through.
    router.submit(face, &[1.0, 1.0])?;
    let expected = "mouth_open=0.500;mouth_x=0.000;smile=0.500;head=0.000,0.000;";
    let mut packet = [0; 1500];
    loop {
        let size = receiver.recv(&mut packet)?;
        let text = std::str::from_utf8(&packet[..size])?;
        println!("{text}");
        if text == expected {
            break;
        }
    }
    router.shutdown();
    println!("own protocol ok");
    Ok(())
}
