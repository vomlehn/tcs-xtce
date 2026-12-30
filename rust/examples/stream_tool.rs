//! Finds the frames of the demo mission's streams, as
//! `tests/stream_check.sh` asks: each line of the file it is given is a
//! stream's name and the next bytes of that stream in hex, and it prints
//! `<stream>:` then the frames those bytes complete, in hex, or ` -`.  Each
//! stream keeps its state from line to line.  The C++ and Python versions of
//! this tool print identical output.
//!
//! Usage: `stream_tool STREAMS`

#[path = "../tests/mission/demo.rs"]
mod demo;

/// XORs each byte with a key, giving out each run of the bytes it makes:
/// what each XOR stream decoder of the demo does.
///
/// # Arguments
///
/// * `k`    - The key.
/// * `data` - The bytes.
/// * `out`  - Called with each run of the bytes it makes, up to 64 at a
///            time.
fn xor_pieces(k: u8, data: &[u8], out: &mut dyn FnMut(&[u8])) {
    let mut buf = [0u8; 64];
    for chunk in data.chunks(buf.len()) {
        for (b, &x) in buf.iter_mut().zip(chunk) {
            *b = x ^ k;
        }
        out(&buf[..chunk.len()]);
    }
}

/// Implements the demo's Descramble algorithm: each byte XOR 0x55.
///
/// # Arguments
///
/// * `data` - The scrambled bytes.
/// * `out`  - Called with each run of descrambled bytes, up to 64 at a
///            time.
///
/// # Returns
///
/// True: every byte can be descrambled.
fn descramble(data: &[u8], out: &mut dyn FnMut(&[u8])) -> bool {
    xor_pieces(0x55, data, out);
    true
}

/// The demo's Invert: the bit's complement, as AutoInvert does without it.
///
/// # Arguments
///
/// * `bit` - The bit.
///
/// # Returns
///
/// Its complement.
fn invert(bit: u8) -> Option<u8> {
    Some(bit ^ 1)
}

/// Implements the demo's Unveil algorithm: each byte XOR the Constant
/// mask it is given.
///
/// # Arguments
///
/// * `i`    - The Constants: the mask, as text.
/// * `data` - The veiled bytes.
/// * `out`  - Called with each run of unveiled bytes, up to 64 at a time.
///
/// # Returns
///
/// True, or false, which stops the stream with an error, when the mask
/// isn't a byte's value.
fn unveil(
    i: &demo::VeiledDecodeInputs,
    data: &[u8],
    out: &mut dyn FnMut(&[u8]),
) -> bool {
    let Ok(mask) = i.mask.parse() else {
        return false;
    };
    xor_pieces(mask, data, out);
    true
}

/// The demo's Turn: the bit XOR the Constant ones it is given, 1.
///
/// # Arguments
///
/// * `i`   - The Constants: ones, as text.
/// * `bit` - The bit.
///
/// # Returns
///
/// What the bit is once inverted.
///
/// # Panics
///
/// If ones isn't 0 or 1.
fn turn(i: &demo::UnveiledInvertInputs, bit: u8) -> Option<u8> {
    Some(bit ^ i.ones.parse::<u8>().expect("ones is a bit"))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Feeds the file's bytes to the demo's streams and prints the frames.
///
/// # Panics
///
/// Without a streams file, if it can't be read or holds bad hex, if it
/// names an unknown stream, or if a stream fails.
fn main() {
    let path = std::env::args().nth(1).expect("usage: stream_tool STREAMS");
    let text = std::fs::read_to_string(path).expect("cannot read streams");
    let mut downlink = demo::DownlinkStream::new();
    let mut uplink = demo::UplinkStream::new();
    let mut deep = demo::DeepStream::new();
    let mut beacon = demo::BeaconStream::new();
    let mut relay = demo::RelayStream::new();
    let mut scrambled = demo::ScrambledStream::new(descramble);
    let mut clear = demo::ClearStream::new(descramble, invert);
    let mut nested = demo::NestedStream::new(descramble, invert);
    let mut veiled = demo::VeiledStream::new(unveil);
    let mut unveiled = demo::UnveiledStream::new(unveil, turn);
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut words = line.split_whitespace();
        let (Some(name), Some(h)) = (words.next(), words.next()) else {
            continue;
        };
        let data: Vec<u8> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("bad hex"))
            .collect();
        let mut frames = Vec::new();
        let mut take = |f: &[u8]| frames.push(hex(f));
        let pushed = match name {
            "downlink" => downlink.push(&data, &mut take),
            "uplink" => uplink.push(&data, &mut take),
            "deep" => deep.push(&data, &mut take),
            "beacon" => beacon.push(&data, &mut take),
            "relay" => relay.push(&data, &mut take),
            "scrambled" => scrambled.push(&data, &mut take),
            "clear" => clear.push(&data, &mut take),
            "nested" => nested.push(&data, &mut take),
            "veiled" => veiled.push(&data, &mut take),
            "unveiled" => unveiled.push(&data, &mut take),
            _ => panic!("unknown stream {name}"),
        };
        if let Err(e) = pushed {
            panic!("{name}: {e}");
        }
        if frames.is_empty() {
            println!("{name}: -");
        } else {
            println!("{name}: {}", frames.join(" "));
        }
    }
}
