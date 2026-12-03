//! Batches of packets, each after its length, in a buffer the caller
//! owns, as the C interface gives them.
//!
//! [`crate::packet::Batch`] owns a growing buffer and reports a bad length
//! as an I/O error; a [`FlatBatch`] works in the caller's fixed buffer and
//! fails with the packet runtime's errors, as C's `xtce_pk_batch` does.

pub use crate::packet::BATCH_LENGTH_BYTES;
use crate::packet::{PacketError, Result};

/// The field the errors of a batch name.
pub const BATCH: &str = "batch";

/// The most bytes of packets the length of a batch can count.
const MOST: u64 = 0xFFFF_FFFF;

/// Several packets in a buffer: the number of bytes that follow, as a
/// 32-bit big-endian integer, then the packets one after another.
///
/// Its fields are the C batch's, which the C interface copies in for each
/// call and back out after it: `buf` is a `&mut [u8]` for the functions
/// that change the batch, a `&[u8]` for those that don't.
#[derive(Debug)]
pub struct FlatBatch<B> {
    /// The buffer, length and packets; its size is the most the batch
    /// may have.
    pub buf: B,
    /// The size of the whole batch, length included.
    pub len: usize,
    /// Where the next packet to decode starts, in bytes from the start.
    pub pos: usize,
}

/// Reads the length at the start of a batch's bytes, as big-endian.
///
/// # Arguments
///
/// * `b` - The bytes; any of the length's that are missing count as 0.
///
/// # Returns
///
/// The length.
fn head(b: &[u8]) -> u32 {
    (0..BATCH_LENGTH_BYTES).fold(0, |v, i| {
        (v << 8) | u32::from(b.get(i).copied().unwrap_or(0))
    })
}

impl<B: AsRef<[u8]>> FlatBatch<B> {
    /// Finds where the next packet goes.
    ///
    /// # Returns
    ///
    /// A pointer `len` bytes past the start of the buffer.
    pub fn tail(&self) -> *mut u8 {
        self.buf.as_ref().as_ptr().cast_mut().wrapping_add(self.len)
    }

    /// Finds the bytes there are for the next packet: never more than the
    /// length can count.
    ///
    /// # Returns
    ///
    /// How many bytes there are at [`FlatBatch::tail`].
    pub fn room(&self) -> usize {
        let room = self.buf.as_ref().len().wrapping_sub(self.len);
        let most =
            MOST.wrapping_sub(self.len.wrapping_sub(BATCH_LENGTH_BYTES) as u64);
        if (room as u64) < most {
            room
        } else {
            most as usize
        }
    }

    /// The bytes of packets not yet decoded.
    ///
    /// # Returns
    ///
    /// The size less where the next packet starts.
    pub fn remaining(&self) -> usize {
        self.len.wrapping_sub(self.pos)
    }

    /// Checks the length at the start of the buffer.
    ///
    /// # Returns
    ///
    /// The number of bytes after the length.
    ///
    /// # Errors
    ///
    /// `BadLength` if they don't fit in the buffer.
    pub fn length(&self) -> Result<usize> {
        let b = self.buf.as_ref();
        let v = head(b);
        if v as usize > b.len().wrapping_sub(BATCH_LENGTH_BYTES) {
            return Err(PacketError::BadLength { field: BATCH });
        }
        Ok(v as usize)
    }

    /// Checks that every packet has been decoded.
    ///
    /// # Errors
    ///
    /// `BadLength` if bytes are left over.
    pub fn finish(&self) -> Result<()> {
        if self.remaining() != 0 {
            return Err(PacketError::BadLength { field: BATCH });
        }
        Ok(())
    }
}

impl<B: AsRef<[u8]> + AsMut<[u8]>> FlatBatch<B> {
    /// Makes an empty batch in a buffer.
    ///
    /// # Arguments
    ///
    /// * `buf` - Where the batch is kept, length and packets: at least
    ///           [`BATCH_LENGTH_BYTES`].  Bytes past what the length can
    ///           count are not used.
    ///
    /// # Returns
    ///
    /// The batch.
    ///
    /// # Errors
    ///
    /// `NoSpace` if `buf` is too small to hold the length.
    pub fn new(buf: B) -> Result<Self> {
        if buf.as_ref().len() < BATCH_LENGTH_BYTES {
            return Err(PacketError::NoSpace { field: BATCH });
        }
        let mut b = Self {
            buf,
            len: 0,
            pos: 0,
        };
        b.clear();
        Ok(b)
    }

    /// Removes every packet.
    pub fn clear(&mut self) {
        self.buf.as_mut()[..BATCH_LENGTH_BYTES].fill(0);
        self.len = BATCH_LENGTH_BYTES;
        self.pos = BATCH_LENGTH_BYTES;
    }

    /// Adds the packet just encoded at [`FlatBatch::tail`], updating the
    /// length.
    ///
    /// # Arguments
    ///
    /// * `n` - The packet's size in bytes.
    pub fn added(&mut self, n: usize) {
        self.len = self.len.wrapping_add(n);
        let total = self.len.wrapping_sub(BATCH_LENGTH_BYTES) as u32;
        self.buf.as_mut()[..BATCH_LENGTH_BYTES]
            .copy_from_slice(&total.to_be_bytes());
    }

    /// Replaces the batch with two reads: one for its length, one for that
    /// many bytes.  On failure the batch is left empty.
    ///
    /// # Arguments
    ///
    /// * `read` - Fills the bytes it is given exactly, returning whether
    ///            it could.
    ///
    /// # Errors
    ///
    /// `BadLength`, before the second read, if the length is more than
    /// the buffer holds; or `Truncated` if `read` fails.
    pub fn read(
        &mut self,
        mut read: impl FnMut(&mut [u8]) -> bool,
    ) -> Result<()> {
        self.clear();
        let got = if read(&mut self.buf.as_mut()[..BATCH_LENGTH_BYTES]) {
            self.length().and_then(|n| {
                let end = BATCH_LENGTH_BYTES + n;
                if read(&mut self.buf.as_mut()[BATCH_LENGTH_BYTES..end]) {
                    Ok(n)
                } else {
                    Err(PacketError::Truncated { field: BATCH })
                }
            })
        } else {
            Err(PacketError::Truncated { field: BATCH })
        };
        match got {
            Ok(n) => {
                self.len = BATCH_LENGTH_BYTES + n;
                Ok(())
            }
            Err(e) => {
                self.clear();
                Err(e)
            }
        }
    }

    /// Takes the bytes the caller put at the start of the buffer as a
    /// whole batch received at once (a datagram, say).
    ///
    /// # Arguments
    ///
    /// * `n` - How many bytes there are.
    ///
    /// # Errors
    ///
    /// `BadLength`, leaving the batch empty, unless its length is the
    /// number of bytes after it.
    pub fn received(&mut self, n: usize) -> Result<()> {
        let bad = Err(PacketError::BadLength { field: BATCH });
        let got = if n < BATCH_LENGTH_BYTES || n > self.buf.as_ref().len() {
            bad
        } else {
            match self.length() {
                Ok(after) if after != n - BATCH_LENGTH_BYTES => bad,
                other => other.map(|_| ()),
            }
        };
        if got.is_err() {
            self.clear();
            return got;
        }
        self.len = n;
        self.pos = BATCH_LENGTH_BYTES;
        Ok(())
    }

    /// Replaces the batch with a copy of a whole batch received elsewhere
    /// (a datagram, say).  Decoding starts again at the first packet.
    ///
    /// # Arguments
    ///
    /// * `data` - The batch, length first.
    ///
    /// # Errors
    ///
    /// `BadLength`, leaving the batch as it was, unless its length is the
    /// number of bytes after it and they fit in the buffer.
    pub fn load(&mut self, data: &[u8]) -> Result<()> {
        let n = data.len();
        if n < BATCH_LENGTH_BYTES
            || n > self.buf.as_ref().len()
            || head(data) as u64 != (n - BATCH_LENGTH_BYTES) as u64
        {
            return Err(PacketError::BadLength { field: BATCH });
        }
        self.buf.as_mut()[..n].copy_from_slice(data);
        self.len = n;
        self.pos = BATCH_LENGTH_BYTES;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A batch refuses a buffer too small for its length, and counts the
    /// packets added to it in its length.
    #[test]
    fn add_and_check() {
        let mut small = [0u8; 3];
        assert_eq!(
            FlatBatch::new(&mut small[..]).unwrap_err(),
            PacketError::NoSpace { field: BATCH }
        );
        let mut buf = [0xffu8; 12];
        let mut b = FlatBatch::new(&mut buf[..]).unwrap();
        assert_eq!((b.len, b.pos, b.room(), b.remaining()), (4, 4, 8, 0));
        b.added(3);
        assert_eq!(&b.buf[..4], &[0, 0, 0, 3]);
        assert_eq!((b.room(), b.remaining(), b.length()), (5, 3, Ok(3)));
        assert!(b.finish().is_err());
        b.pos = b.len;
        assert_eq!(b.finish(), Ok(()));
        b.buf[..4].copy_from_slice(&[0, 0, 0, 9]);
        assert!(b.length().is_err());
    }

    /// A batch is read length first, received whole or loaded, and is
    /// refused when its length doesn't match.
    #[test]
    fn read_receive_load() {
        let sent = [0u8, 0, 0, 2, 7, 8];
        let mut buf = [0u8; 8];
        let mut b = FlatBatch::new(&mut buf[..]).unwrap();
        let mut at = 0;
        let mut source = |out: &mut [u8]| {
            let ok = at + out.len() <= sent.len();
            if ok {
                out.copy_from_slice(&sent[at..at + out.len()]);
                at += out.len();
            }
            ok
        };
        assert_eq!(b.read(&mut source), Ok(()));
        assert_eq!((b.len, b.pos, &b.buf[4..6]), (6, 4, &[7u8, 8][..]));
        assert_eq!(
            b.read(&mut source),
            Err(PacketError::Truncated { field: BATCH })
        );
        assert_eq!(b.len, 4);
        assert_eq!(b.load(&sent), Ok(()));
        assert_eq!(
            b.load(&sent[..5]),
            Err(PacketError::BadLength { field: BATCH })
        );
        assert_eq!(b.len, 6);
        b.buf[..6].copy_from_slice(&sent);
        assert_eq!(b.received(6), Ok(()));
        assert!(b.received(5).is_err());
        assert_eq!(b.len, 4);
        assert!(b.received(2).is_err());
        let big = [0u8, 0, 0, 5, 1, 2, 3, 4, 5];
        assert!(b.load(&big).is_err());
    }
}
