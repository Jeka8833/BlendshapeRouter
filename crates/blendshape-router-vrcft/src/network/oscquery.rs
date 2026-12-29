//! Reads the addresses and the values of a game over HTTP.
//!
//! `vrchat_osc` can read too, but it does not look at the code of the answer, so "no such address" and a
//! failure look the same, and one unusual node makes the whole tree unreadable.
use super::{OscNode, OscReadResult};
use crate::{OscType, OscValue};
use http_body_util::{BodyExt, Empty, Limited};
use hyper::body::Bytes;
use hyper::header::HOST;
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde_json::Value;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::TcpStream;

/// A tree of an avatar has some hundred kilobytes, the one of a very large avatar several megabytes.
const LARGEST_ANSWER: usize = 64 << 20;
/// `/avatar/change` and `?HOST_INFO` have some hundred bytes. They are read before the filter is asked, so any
/// program in the network can answer here. In memory JSON takes up to 25 times more than its text.
const LARGEST_SHORT_ANSWER: usize = 64 << 10;

type AnyError = Box<dyn std::error::Error + Send + Sync>;

/// Bytes that are allowed in the path of a URL.
fn is_plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte)
}

/// The allowed bytes stay, everything else becomes `%XX`.
fn encode_path(path: &str) -> String {
    let mut result = String::new();
    for byte in path.bytes() {
        if is_plain(byte) {
            result.push(byte.into());
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

fn largest_answer(path: &str, query: &str) -> usize {
    let is_short = path == "/avatar/change" || query == "?HOST_INFO";
    if is_short { LARGEST_SHORT_ANSWER } else { LARGEST_ANSWER }
}

/// `None`: the game does not have this address.
async fn get(server: SocketAddr, path: &str, query: &str) -> Result<Option<Value>, AnyError> {
    let stream = TcpStream::connect(server).await?;
    let (mut sender, connection) =
        hyper::client::conn::http1::handshake(TokioIo::new(stream)).await?;
    // The connection ends together with this function.
    let request = Request::get(format!("{}{query}", encode_path(path)))
        .header(HOST, server.to_string())
        .body(Empty::<Bytes>::new())?;
    let read = async move {
        let answer = sender.send_request(request).await?;
        match answer.status() {
            StatusCode::NOT_FOUND => return Ok(None),
            StatusCode::NO_CONTENT => return Ok(Some(Value::Null)),
            StatusCode::OK => {}
            other => return Err(format!("the game answered {other}").into()),
        }
        let body = Limited::new(answer.into_body(), largest_answer(path, query));
        let body = body.collect().await?.to_bytes();
        let body = body.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&body);
        Ok(Some(serde_json::from_slice(body)?))
    };
    let (mut read, mut connection) = (std::pin::pin!(read), std::pin::pin!(connection));
    tokio::select! {
        result = &mut read => result,
        // The connection can end before the last bytes are read.
        _ = &mut connection => read.await,
    }
}

/// The same with a time limit.
pub(super) async fn ask(
    server: SocketAddr,
    path: &str,
    query: &str,
    limit: Duration,
) -> Result<Option<Value>, AnyError> {
    tokio::time::timeout(limit, get(server, path, query)).await?
}

fn types(node: &Value) -> Option<Vec<OscType>> {
    let letters = node["TYPE"].as_str().filter(|t| !t.is_empty())?;
    let one = |letter| match letter {
        'f' | 'd' => Some(OscType::Float32),
        'T' | 'F' => Some(OscType::Bool),
        'i' => Some(OscType::Int32),
        's' | 'S' | 'c' => Some(OscType::Text),
        'b' => Some(OscType::Blob),
        _ => None,
    };
    // An unknown type: the address is shown, but its values cannot be used.
    Some(letters.chars().map(one).collect::<Option<_>>().unwrap_or_default())
}

/// Empty if there is no value. VRChat sometimes gives an empty object instead of it.
fn values(node: &Value) -> Vec<OscValue> {
    let types = types(node).unwrap_or_default();
    let Some(values) = node["VALUE"].as_array().filter(|v| v.len() == types.len()) else {
        return Vec::new();
    };
    let one = |(value, value_type): (&Value, &OscType)| match value_type {
        OscType::Bool => value.as_bool().map(OscValue::Bool),
        OscType::Int32 => value.as_i64().and_then(|v| v.try_into().ok()).map(OscValue::Int32),
        OscType::Float32 => value.as_f64().map(|v| OscValue::Float32(v as f32)),
        OscType::Text => value.as_str().map(|v| OscValue::Text(v.into())),
        OscType::Blob => None,
    };
    values.iter().zip(&types).map(one).collect::<Option<_>>().unwrap_or_default()
}

/// All addresses with a type, in the order of their names.
pub(super) fn nodes(root: &Value) -> Vec<OscNode> {
    let mut result = Vec::new();
    let mut open = vec![root];
    while let Some(node) = open.pop() {
        if let (Some(address), Some(types)) = (node["FULL_PATH"].as_str(), types(node)) {
            // 1 is reading, 2 is writing. Both without the field.
            let access = node["ACCESS"].as_u64().unwrap_or(3);
            result.push(OscNode {
                address: address.into(),
                types,
                readable: access & 1 != 0,
                writable: access & 2 != 0,
                values: values(node),
            });
        }
        open.extend(node["CONTENTS"].as_object().into_iter().flat_map(|c| c.values()));
    }
    result.sort_by(|a, b| a.address.cmp(&b.address));
    result
}

/// The node with this address in the whole tree.
pub(super) fn find<'a>(root: &'a Value, address: &str) -> Option<&'a Value> {
    let mut open = vec![root];
    while let Some(node) = open.pop() {
        if node["FULL_PATH"] == address {
            return Some(node);
        }
        open.extend(node["CONTENTS"].as_object().into_iter().flat_map(|c| c.values()));
    }
    None
}

/// The ID of the avatar. Not only `avtr_...`: ChilloutVR has other ones.
pub(super) fn avatar_id(node: &Value) -> Option<String> {
    match node["VALUE"].get(0)? {
        Value::String(id) if !id.is_empty() => Some(id.clone()),
        Value::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// Where the game takes OSC packets. `here`: the game runs on this computer.
pub(super) fn osc_address(info: &Value, service: SocketAddr, here: bool) -> SocketAddr {
    let port = info["OSC_PORT"].as_u64().and_then(|p| p.try_into().ok()).unwrap_or(service.port());
    let ip = info["OSC_IP"].as_str().and_then(|ip| ip.parse::<IpAddr>().ok());
    // "127.0.0.1" of a game on another computer means that computer, not ours.
    let ip = ip.filter(|ip| here || !ip.is_loopback());
    SocketAddr::new(ip.unwrap_or(service.ip()), port)
}

/// The last folder before a name that has to be encoded. `None`: there is no such name.
fn plain_folder(address: &str) -> Option<&str> {
    let first = address.bytes().position(|b| !is_plain(b))?;
    let end = address.as_bytes()[..first].iter().rposition(|b| *b == b'/')?;
    Some(if end == 0 { "/" } else { &address[..end] })
}

pub(super) async fn read(server: SocketAddr, address: &str, limit: Duration) -> OscReadResult {
    let node = async {
        let node = get(server, address, "").await?;
        // ChilloutVR does not understand `%XX`, so a name like `#MouthOpen` is only in its folder.
        let (None, Some(folder)) = (&node, plain_folder(address)) else { return Ok(node) };
        let folder = get(server, folder, "").await?;
        Ok::<_, AnyError>(folder.and_then(|f| find(&f, address).cloned()))
    };
    let Ok(Ok(node)) = tokio::time::timeout(limit, node).await else {
        return OscReadResult::NoConnection;
    };
    match node {
        None => OscReadResult::NoAddress,
        Some(node) => match values(&node) {
            values if values.is_empty() => OscReadResult::NoValue,
            values => OscReadResult::Values(values),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn addresses_are_encoded() {
        assert_eq!(encode_path("/avatar/parameters/a b"), "/avatar/parameters/a%20b");
        assert_eq!(encode_path("/Лицо?x#%"), "/%D0%9B%D0%B8%D1%86%D0%BE%3Fx%23%25");
        assert_eq!(plain_folder("/avatar/parameters/#Echo/v2/JawOpen"), Some("/avatar/parameters"));
        assert_eq!(plain_folder("/avatar/Лицо/a b"), Some("/avatar"));
        assert_eq!((plain_folder("/a b"), plain_folder("/avatar/change")), (Some("/"), None));
    }

    #[test]
    fn only_a_tree_may_be_large() {
        const SHORT: usize = 64 << 10;
        let cases = [
            ("/avatar/change", "", SHORT, true),
            ("/avatar/change", "", SHORT + 1, false),
            ("/", "?HOST_INFO", SHORT, true),
            ("/", "?HOST_INFO", SHORT + 1, false),
            ("/", "", 5 << 20, true),
        ];
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for (.., size, _) in cases {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = stream.read(&mut [0; 4096]).unwrap();
                let body = format!("\"{}\"", "x".repeat(size - 2));
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\n");
                // The other side does not wait for the end of a long answer.
                let _ = stream.write_all((head + &body).as_bytes());
            }
        });
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        for (path, query, size, is_read) in cases {
            let answer = runtime.block_on(ask(server, path, query, Duration::from_secs(5)));
            assert_eq!(answer.is_ok(), is_read, "{path}{query}, {size} bytes: {:?}", answer.err());
        }
    }

    #[test]
    fn a_tree_with_unusual_nodes_is_read() {
        let root = json!({ "FULL_PATH": "/", "ACCESS": 0, "CONTENTS": {
            "avatar": { "FULL_PATH": "/avatar", "ACCESS": 0, "CONTENTS": {
                "change": { "FULL_PATH": "/avatar/change", "TYPE": "s", "ACCESS": 3, "VALUE": ["avtr_1"] },
                "a": { "FULL_PATH": "/avatar/a", "TYPE": "T", "ACCESS": 3, "VALUE": [false] },
                "b": { "FULL_PATH": "/avatar/b", "TYPE": "f", "ACCESS": 1, "VALUE": [{}] },
                "c": { "FULL_PATH": "/avatar/c", "TYPE": "ffff", "ACCESS": 2 },
                "d": { "FULL_PATH": "/avatar/d", "TYPE": "[ii]?", "VALUE": [1, 2] },
                "e": { "FULL_PATH": "/avatar/e", "TYPE": "i", "VALUE": [99999999999_i64] },
                "f": { "FULL_PATH": "/avatar/f", "TYPE": "f", "VALUE": 5 },
                // From the real VRChat: `/usercamera/Zoom`, `/usercamera/Pose`, `/dolly/Export`, `/tracking/face/v1`.
                "g": { "FULL_PATH": "/avatar/g", "TYPE": "f", "ACCESS": 3, "VALUE": ["NaN"] },
                "h": { "FULL_PATH": "/avatar/h", "TYPE": "ff", "ACCESS": 1, "VALUE": [[0.0, 0.0]] },
                "i": { "FULL_PATH": "/avatar/i", "TYPE": "s", "ACCESS": 2, "VALUE": [null] },
                "j": { "FULL_PATH": "/avatar/j", "TYPE": "b", "ACCESS": 2 },
            } },
        } });
        let nodes = nodes(&root);
        let short: Vec<_> = nodes
            .iter()
            .map(|n| (&n.address[8..], n.types.len(), n.readable, n.writable, n.values.len()))
            .collect();
        assert_eq!(
            short,
            [
                ("a", 1, true, true, 1),
                ("b", 1, true, false, 0),
                ("c", 4, false, true, 0),
                ("change", 1, true, true, 1),
                ("d", 0, true, true, 0),
                ("e", 1, true, true, 0),
                ("f", 1, true, true, 0),
                ("g", 1, true, true, 0),
                ("h", 2, true, false, 0),
                ("i", 1, false, true, 0),
                ("j", 1, false, true, 0),
            ]
        );
        assert_eq!(nodes[3].values, [OscValue::Text("avtr_1".into())]);
    }

    #[test]
    fn ids_of_avatars() {
        let id = |value| avatar_id(&json!({ "TYPE": "s", "VALUE": value }));
        assert_eq!(id(json!(["avtr_x"])).as_deref(), Some("avtr_x"));
        assert_eq!(id(json!(["5d3b-cvr"])).as_deref(), Some("5d3b-cvr"));
        assert_eq!(id(json!([17])).as_deref(), Some("17"));
        for nothing in [json!([{}]), json!([]), json!([""]), json!(null), json!({})] {
            assert_eq!(id(nothing), None);
        }
    }

    #[test]
    fn the_osc_address_of_another_computer() {
        let there: SocketAddr = "192.168.1.5:7000".parse().unwrap();
        let address = |ip, here| {
            osc_address(&json!({ "OSC_IP": ip, "OSC_PORT": 9000 }), there, here).to_string()
        };
        assert_eq!(address("127.0.0.1", false), "192.168.1.5:9000");
        assert_eq!(address("::1", false), "192.168.1.5:9000");
        assert_eq!(address("192.168.1.6", false), "192.168.1.6:9000");
        // Our own computer can also be found under its address in the network.
        assert_eq!(address("127.0.0.1", true), "127.0.0.1:9000");
        assert_eq!(osc_address(&json!({}), there, false), there);
    }
}
