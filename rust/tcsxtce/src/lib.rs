//! The runtime for the packet codecs that tcs-xtce generates from a mission's
//! OMG XTCE (XML Telemetric and Command Exchange) document: flight software,
//! run aboard the vehicle and on the ground alike.
//!
//! Generated code packs and unpacks its packets through [`packet`], into the
//! managed, preallocated buffers of [`buffer`]; code generated with
//! `--dynamic-allocations false` holds its arrays, strings and binary fields
//! in the fixed-capacity types of [`fixed`], and so never allocates.
//!
//! Two programs that exchange packets check that they were built from the
//! same XTCE by comparing the [`digest`] of it, which reads only as much XML
//! as that takes, and computes the same digest in every language.
//!
//! This crate is only what generated code and that check run on. Reading and
//! writing XTCE documents in full, and the compiler, are tcs-xtce's, which
//! are software tools: see the `tcs-xtce` crate.
//!
//! Every type here is Send and Sync, so values can be handed to other
//! threads and shared between them.  The only unsafe code is the calls to
//! three of the C library's functions, in [`packet`], which keep the
//! results the same as the other languages' runtimes give; nothing else
//! may be unsafe.

// Not forbid, so that the C library's calls can be allowed where they are.
#![deny(unsafe_code)]

pub mod buffer;
pub mod digest;
pub mod error;
pub mod fixed;
pub mod packet;
pub mod value;

pub use buffer::{Buffer, DEFAULT_CAPACITY};
pub use error::{Error, Result};
pub use packet::{Codec, Packet, PacketError};
pub use value::Value;

/// Refuses to build unless a type can be sent to and shared between
/// threads; generated code calls it, in a constant, for each of its types.
///
/// # Type Parameters
///
/// * `T` - The type, which must be Send and Sync.
pub const fn assert_send_sync<T: Send + Sync + ?Sized>() {}

// Every public type of the runtime can be sent to another thread and
// shared between threads.
const _: () = {
    use packet::*;
    assert_send_sync::<Buffer>();
    assert_send_sync::<Error>();
    assert_send_sync::<fixed::CapacityError>();
    assert_send_sync::<fixed::FixedVec<u8, 1>>();
    assert_send_sync::<fixed::FixedString<1>>();
    assert_send_sync::<PacketError>();
    assert_send_sync::<Codec>();
    assert_send_sync::<Batch>();
    assert_send_sync::<BitReader<'static>>();
    assert_send_sync::<Stash>();
    assert_send_sync::<BitWriter<'static>>();
    assert_send_sync::<ByteOrder<'static>>();
    assert_send_sync::<Checksum>();
    assert_send_sync::<IntEncoding>();
    assert_send_sync::<Uint<2>>();
    assert_send_sync::<Int<2>>();
    assert_send_sync::<Rounding>();
    assert_send_sync::<FloatFormat>();
    assert_send_sync::<MathOperator>();
    assert_send_sync::<Charset>();
    assert_send_sync::<StringSpec<'static>>();
    assert_send_sync::<AlarmLevel>();
    assert_send_sync::<Alarm>();
    assert_send_sync::<Alarms<1>>();
    assert_send_sync::<AlarmState<1>>();
    assert_send_sync::<Pcm>();
    assert_send_sync::<FrameSpec<'static>>();
    assert_send_sync::<FrameSync<'static, 1, 1>>();
    assert_send_sync::<FlagSpec>();
    assert_send_sync::<FlagSync<1, 1>>();
    assert_send_sync::<Output>();
    assert_send_sync::<Outputs<1>>();
    assert_send_sync::<Dfa>();
    assert_send_sync::<BinaryFromFn>();
    assert_send_sync::<BinaryToFn>();
    assert_send_sync::<TimeFromFn>();
    assert_send_sync::<TimeToFn>();
    assert_send_sync::<BitInvert>();
    assert_send_sync::<StreamDecode>();
};
