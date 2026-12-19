"""Print random packet vectors for tests/mission/demo.xtce.

Each packet has a valid CCSDS header for one of the demo's packet types (or
an unknown one) followed by random bytes, so decoding exercises valid
packets as well as every kind of failure.  The packet length mostly ends
the packet where the generated Python codec stops decoding it, so the rest
of the random bytes follow the packet; sometimes it covers them all, and
sometimes it is wrong.  The output has the format of
vectors.txt.

Usage: python3 random_vectors.py SEED COUNT

It needs the generated Python codec, which ``make packets`` writes.
"""

import math
import re
import random
import struct
import sys
from pathlib import Path

TOP = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(TOP / "python"), str(TOP / "python" / "tests" / "mission")]

import demo  # noqa: E402
from tcsxtce.packet import PacketError  # noqa: E402


def number(text: str) -> float:
    """Reads a Constant's text as a number, all of it: ``10O`` is none.

    Args:
        text: The text.

    Returns:
        The number, or NaN if the text is not one.
    """
    if re.fullmatch(r"-?[0-9]+(\.[0-9]+)?", text) is None:
        return math.nan
    return float(text)


def total(a, b, items, probe, answer, code, two):
    """The demo's Total: the sum of its inputs.

    Args:
        a:      TyA.
        b:      TyB, or None when it is absent, which counts as 1000.
        items:  TyList's elements.
        probe:  TyProbe.
        answer: TyAnswer's raw text, which counts as its length.
        code:   TyCode's raw bytes, which count as their sum.
        two:    The Constant two, as text.

    Returns:
        The sum, as the one output; None if two is not a number.
    """
    n = number(two)
    if math.isnan(n):
        return None
    return (a + (1000 if b is None else b) + sum(items) + probe.id_
            + probe.gain0 + probe.gain1 + len(answer) + sum(code) + n,)


# The custom algorithms the packet tools register. Each is given its inputs
# as keyword arguments; MinMax's Constant ten is text, which it reads as a
# number.
demo.HOOKS.update(is_even=lambda hk_a: hk_a % 2 == 0,
                  min_max=lambda hk_a, hk_c, ten: (min(hk_a, hk_c, number(ten)),
                                                   max(hk_a, hk_c,
                                                       number(ten))),
                  bands=lambda a: int(a / 50.0), total=total,
                  twice=lambda d, start, end: 2 * sum(d[start // 8:end // 8]))
# The demo's transforms: Expand doubles every byte, Shrink takes every
# other one (and gives nothing when a pair differs); Mask and Unmask are XOR
# 0x5A.  The decoding ones say how many bytes they take: all of them.
demo.HOOKS.update(expand=lambda b: bytes(x for x in b for _ in range(2)),
                  shrink=lambda b: ((len(b), bytes(b[::2])) if len(b) % 2 == 0
                                    and b[::2] == b[1::2] else None),
                  mask=lambda b: bytes(x ^ 0x5A for x in b),
                  unmask=lambda b: (len(b), bytes(x ^ 0x5A for x in b)))


def unstuff(b):
    """A length byte and that many bytes: those bytes."""
    return (1 + b[0], bytes(b[1:1 + b[0]])) if b and len(b) > b[0] else None


def ms(s):
    """Seconds as whole milliseconds, or None outside 0 to 2**32 - 1."""
    v = math.floor(s * 1000.0 + 0.5) if math.isfinite(s) else -1
    return v if 0 <= v < 1 << 32 else None


def var_from(b):
    """Decodes a LEB128 varint of one to five bytes, in milliseconds: the
    demo's VarFrom transform.

    Args:
        b: The bytes the varint starts.

    Returns:
        How many bytes it takes and its value in seconds, or None if it
        doesn't end within five bytes.
    """
    v = 0
    for i, x in enumerate(b[:5]):
        v |= (x & 0x7F) << 7 * i
        if not x & 0x80:
            return i + 1, v / 1000.0
    return None


def var_to(s):
    """Encodes a time as a LEB128 varint of milliseconds: the demo's VarTo
    transform.

    Args:
        s: The time in seconds.

    Returns:
        The varint, or None if the time isn't 0 to 2**32 - 1 milliseconds.
    """
    v, out = ms(s), bytearray()
    if v is None:
        return None
    while v >= 0x80:
        out.append(v & 0x7F | 0x80)
        v >>= 7
    return bytes(out + bytes([v]))


# Stuff and Unstuff frame bytes with their length; MsFrom and MsTo are
# milliseconds in four bytes, VarFrom and VarTo milliseconds in a varint.
demo.HOOKS.update(stuff=lambda b: bytes([len(b)]) + bytes(b) if len(b) < 256
                  else None, unstuff=unstuff,
                  ms_from=lambda b: (4, int.from_bytes(b[:4], "big") / 1000.0),
                  ms_to=lambda s: None if ms(s) is None
                  else ms(s).to_bytes(4, "big"), var_from=var_from,
                  var_to=var_to)


def header(rng, packet_type, apid):
    """A random primary header; packet_length() fills in its length.

    Args:
        rng:         The random number generator.
        packet_type: 0 for telemetry, 1 for a command, which has a fixed
                     version, secondary header flag and sequence flags.
        apid:        The APID.

    Returns:
        The six header bytes, the packet length zero.
    """
    seq = rng.randrange(1 << 14)
    word0 = (packet_type << 12) | (rng.randrange(2) << 11) | apid
    if packet_type:
        word0 = (1 << 12) | apid  # commands carry fixed version and flags
        seq |= 3 << 14
    else:
        seq |= rng.randrange(4) << 14
    return word0.to_bytes(2, "big") + seq.to_bytes(2, "big") + bytes(2)


def with_length(data: bytes, total: int) -> bytes:
    """The first ``total`` bytes of ``data``, with the CCSDS packet length
    (bytes after the header, minus 1) saying so."""
    return (data[:4] + ((total - 7) % (1 << 16)).to_bytes(2, "big")
            + data[6:total])


def decoded_size(kind, data: bytes) -> int:
    """The size at which the codec stops decoding ``data``: the shortest
    packet that doesn't fail for being too short or too long.

    Args:
        kind: The codec's packet kind, demo.CCSDSPacketKind or
              demo.CCSDSCommandKind.
        data: The packet, header first, and whatever follows it.

    Returns:
        The size in bytes, or ``len(data)`` if every size fails so.
    """
    for total in range(7, len(data) + 1):
        try:
            kind.decode(with_length(data, total))
            return total
        except PacketError as e:
            if e.kind not in ("Truncated", "BadLength"):
                return total
    return len(data)


def packet_length(rng, kind, data: bytes) -> bytes:
    """``data`` with a packet length that ends where decoding stops, covers
    all of it, or is wrong.

    Args:
        rng:  The random number generator.
        kind: The codec's packet kind, as for decoded_size().
        data: The packet, header first, and whatever follows it.

    Returns:
        ``data`` with the header's packet length replaced.
    """
    r = rng.random()
    if r < 0.6:
        n = decoded_size(kind, data)
    elif r < 0.8:
        n = len(data)
    elif r < 0.9:
        n = decoded_size(kind, data) + rng.choice([-2, -1, 1, 2])
    else:
        n = rng.randrange(1 << 16) + 7
    return data[:4] + ((n - 7) % (1 << 16)).to_bytes(2, "big") + data[6:]


def bits(fields) -> bytes:
    """(width, value) pairs packed most significant bit first."""
    s = "".join(format(v & ((1 << n) - 1), f"0{n}b") for n, v in fields)
    s += "0" * (-len(s) % 8)
    return int(s, 2).to_bytes(len(s) // 8, "big")


def samples(rng, sec_hdr):
    """A Samples body: counts and sizes mostly in range, contents random.

    Args:
        rng:     The random number generator.
        sec_hdr: Nonzero if the packet has a secondary header.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 3, 6, rng.randrange(8)])
    f = [(8, n)] + [(16, rng.randrange(1 << 16)) for _ in range(min(n, 7))]
    if sec_hdr:
        f += [(4, rng.randrange(16)) for _ in range(6)]
    for i in range(4):
        n = 1 if i == 0 else 2
        f += [(1, rng.randrange(2)) for _ in range(n)]
    size = rng.choice([0, 2, 5, 10, rng.randrange(12)])
    text = b"".join(rng.choice([b"a", b"z", b"\0", b"\xc3\xa9", b"\xff"])
                    for _ in range(size))[:size]
    # Mostly with the terminator within the size, which decoding needs
    # under --resolve-open missing-terminator:runtime-error, the default.
    if size and rng.randrange(4):
        text = text[:size - 1] + b"\0"
    f += [(8, size)] + [(8, c) for c in text]
    size = rng.choice([0, 3, 8, rng.randrange(10)])
    f += [(8, size)] + [(8, rng.randrange(256)) for _ in range(min(size, 8))]
    return bits(f)


def targets(rng, sec_hdr):
    """A Targets body: a target count mostly in range, random targets.

    Args:
        rng:     The random number generator.
        sec_hdr: Nonzero if the packet has a secondary header.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 3, rng.randrange(5)])
    f = [(16, rng.randrange(1 << 16)), (16, rng.randrange(1 << 16)), (8, n)]
    for _ in range(min(n, 4)):
        name = bytes(rng.choice(b"ab\xc3\xa9\xff")
                     for _ in range(rng.choice([0, 3, 15, 16])))
        f += [(4, rng.randrange(16)), (8, rng.choice([0, 2, 20, 200]))]
        f += [(8, c) for c in name + b"\0"]
        f += ([(16, rng.randrange(1 << 16)) for _ in range(2)]
              + [(4, rng.randrange(16)) for _ in range(2)])
    if sec_hdr:
        f += [(16, rng.randrange(1 << 16)) for _ in range(2)]
    return bits(f)


def dump(rng) -> bytes:
    """A Dump body: a calibrated record count mostly from 0 to 6.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    raw = rng.choice([8, 9, 10, 12, 20, rng.randrange(256)])  # -4 + raw / 2
    n = max(round(-4 + raw / 2 + 1e-9), 0)
    body = bytes([rng.randrange(256), raw]) + rng.randbytes(min(n, 8))
    return body + rng.randbytes(rng.choice([0, 0, 1, 5]))


def log(rng) -> bytes:
    """A Log body: a record count mostly in range, 32-bit records."""
    n = rng.choice([0, 1, 3, 6, rng.randrange(8)])
    return bytes([n]) + rng.randbytes(4 * min(n, 7) + rng.choice([0, 1, 2, 2]))


def batches(rng) -> bytes:
    """A Batches body: counts and sizes mostly in range, random values.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 3, 6, rng.randrange(8)])
    f = [(8, n)]
    for _ in range(min(n, 7)):
        size = rng.choice([0, 1, 3, rng.randrange(16)])
        f += ([(4, size)]
              + [(8, rng.randrange(256)) for _ in range(min(size, 4))])
    return bits(f)


def reply(rng) -> bytes:
    """A Reply body: mostly valid answers, codes and notes.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    answer = rng.choice(
        [b"yes\0", b"yes\0", b"no\0\0", b"no\0z", b"yes!", rng.randbytes(4)])
    code = rng.choice(
        [b"ABC", b"ABC", b"\xc3\xa9a", b"a\xff\0", rng.randbytes(3)])
    size = rng.choice([0, 2, 8, rng.randrange(12)])
    note = b"".join(rng.choice([b"h", b"i", b"\xc3\xa9"])
                    for _ in range(size))[: min(size, 8)]
    if note and rng.random() < 0.2:
        note = note[:-1] + b"\xff"
    return answer + code + bytes([size]) + note


def frame(rng) -> bytes:
    """A Frame body: a kind that picks the body size, and a gap.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    kind = rng.choice([0, 1, 2, rng.randrange(256)])
    gap = rng.randrange(16)
    body = {1: 2, 2: 4}.get(kind, 0)
    f = [(8, kind), (4, gap)] + [(8, rng.randrange(256)) for _ in range(body)]
    return bits(f + [(gap, 0), (1, rng.randrange(2))])


def route(rng) -> bytes:
    """A Route body: a header whose members give the stop count and
    whether there is a detour."""
    kind, n = (rng.choice([1, 2, rng.randrange(16)]),
               rng.choice([0, 1, 3, rng.randrange(16)]))
    return bytes([kind << 4 | n]) + rng.randbytes(min(n, 4) + (kind == 2))


def probe(rng) -> bytes:
    """A probe body: two probes, the first mostly with Id 1, and data
    sized by the second probe's first gain.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    ident, size = (rng.choice([1, 1, rng.randrange(16)]),
                   rng.choice([0, 2, rng.randrange(16)]))
    head = bits([(4, ident), (8, rng.randrange(256)), (4, rng.randrange(16)),
                 (4, size), (4, rng.randrange(16))])
    return head + rng.randbytes(size) + rng.randbytes(rng.choice([0, 1]))


def tally(rng) -> bytes:
    """A Tally body.

    It is a count mostly in range, then the tallies, data sized by the
    first, an extra byte when the second is 7 and another when there are
    three or more.  Short counts leave those elements missing.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 2, 2, 3, 3, 4, rng.randrange(8)])
    tallies = [rng.choice([0, 1, 2, 7, rng.randrange(256)])
               for _ in range(min(n, 4))]
    if tallies and rng.random() < 0.8:
        tallies[0] = rng.randrange(4)  # mostly data that is there
    body = bytes([n] + tallies)
    if tallies:
        body += rng.randbytes(min(tallies[0], 4))
    if len(tallies) > 1 and tallies[1] == 7:
        body += rng.randbytes(1)
    if n >= 3:
        body += rng.randbytes(1)
    return body


def records(rng) -> bytes:
    """A RecordList body.

    It is a count mostly in range, records of a length byte and that many
    bytes, and a label after its length byte, now and then too long.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 2, 3, 3, rng.randrange(6)])
    out = bytes([n])
    for _ in range(min(n, 4)):
        k = rng.randrange(5)
        out += bytes([k]) + rng.randbytes(k)
    k = rng.choice([0, 3, 16, rng.randrange(20)])
    return out + bytes([k]) + text(rng, "abc", "ascii", k)


def stuffed(rng) -> bytes:
    """A StuffBlock body.

    It is Stuffed's four bytes, mostly a length byte of 3 and three
    bytes, a byte, four bytes of milliseconds, a varint of milliseconds
    in two bytes and a byte; now and then a length Unstuff can't take or
    a varint of another size.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    out = bytes([3 if rng.random() < 0.8 else rng.randrange(256)])
    out += rng.randbytes(3) + rng.randbytes(5)
    v = rng.choice([rng.randrange(1 << 7, 1 << 14)] * 4
                   + [0, rng.randrange(1 << 7), rng.randrange(1 << 32)])
    var = bytearray()
    while v >= 0x80:
        var.append(v & 0x7F | 0x80)
        v >>= 7
    var.append(v)
    if rng.random() < 0.1:
        var = bytearray(x | 0x80 for x in rng.randbytes(rng.randrange(1, 7)))
    return out + bytes(var) + rng.randbytes(1)


def bcd(rng, digits: int, packed: bool) -> bytes:
    """BCD digits, now and then one above 9.

    Args:
        rng:    The random number generator.
        digits: How many digits; even when packed.
        packed: Whether two digits share a byte; if not, each has a byte
                whose high nibble is now and then 1.

    Returns:
        The digits' bytes, most significant first.
    """
    out = []
    for _ in range(digits):
        d = rng.randrange(10) if rng.random() < 0.95 else rng.randrange(16)
        out.append(d if packed else d | (rng.random() < 0.03) << 4)
    if packed:
        return bytes((a << 4) | b for a, b in zip(out[::2], out[1::2]))
    return bytes(out)


def text(rng, chars: str, codec: str, n: int) -> bytes:
    return "".join(rng.choice(chars) for _ in range(n)).encode(codec)


def encodings(rng) -> bytes:
    """An Encodings body.

    It holds random integers and float bits (every float format's special
    values among them), BCD digits mostly valid, and strings in each
    character set, now and then invalid.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    body = rng.randbytes(8) + bcd(rng, 4, True) + bcd(rng, 2, False)
    body += rng.randbytes(2 + 10 + 16 + 4 + 6 + 4 + 8 + 4 + 8 + 16 + 2 + 4 + 5)
    n = rng.choice([0, 3, 5, 8])
    body += (text(rng, "aüßÀ", "latin-1", n) + bytes(8))[:8]
    ansi = text(rng, "a€5ž", "cp1252", rng.randrange(7))
    body += (ansi + b"\n") if rng.random() < 0.9 else b"\x81\n"
    # XTCE's UTF-16 starts with a byte order mark, mostly big endian, now
    # and then little endian, and rarely missing, which fails.
    wide = b"\xfe\xff" + text(rng, "aé😀", "utf-16-be", rng.randrange(4))
    if rng.random() < 0.1:
        wide = b"\xff\xfe" + text(rng, "aé", "utf-16-le", 2)
    elif rng.random() < 0.05:
        wide = text(rng, "aé", "utf-16-be", 2)
    body += bytes([len(wide)]) + wide
    name = text(rng, "Zoë", "utf-16-le", rng.randrange(5))
    body += (name + bytes(8))[:8]
    body += text(rng, "a😀é", "utf-32-be", rng.randrange(4)) + bytes(4)
    body += text(rng, "hi\r", "utf-8", rng.randrange(6)) + b"\r\n"
    return body


def configure(rng) -> bytes:
    """A Configure body: a TI gain, a UTF-16 label, BCD digits, flags."""
    label = text(rng, "Hié😀", "utf-16-be", rng.randrange(3))
    return (rng.randbytes(4) + bytes([len(label)]) + label + bcd(rng, 4, True)
            + rng.randbytes(2))


def checked(rng, header: bytes):
    """A Checked packet or body.

    Half the time it is a whole packet encoded by the codec, header and
    all, with every checksum right, but now and then with a bit wrong;
    otherwise it is a random body, which the checksums mostly reject.

    Args:
        rng:    The random number generator.
        header: The primary header, whose secondary header flag the
                encoded packet copies.

    Returns:
        The bytes, and True if they are the whole packet or False if they
        are a body to follow the header.
    """
    if rng.random() < 0.5:
        return rng.randbytes(11), False
    p = demo.Checked(
        sec_hdr_flag=bool(header[0] & 0x08),
        seq_flags=demo.SeqFlagsType.UNSEGMENTED,
        seq_count=rng.randrange(1 << 14), counter=rng.randrange(256),
        block_data=rng.randrange(1 << 16), spare=rng.randrange(128))
    data = bytearray(p.to_bytes())
    if rng.random() < 0.2:  # one bit wrong
        data[rng.randrange(len(data))] ^= 1 << rng.randrange(8)
    return bytes(data), True


def guarded(rng, header: bytes) -> bytes:
    """A whole Guarded packet, encoded by the codec, sometimes with a bit
    wrong.

    Args:
        rng:    The random number generator.
        header: The primary header, whose secondary header flag the packet
                copies.

    Returns:
        The packet's bytes.
    """
    on = rng.random() < 0.7
    p = demo.Guarded(sec_hdr_flag=bool(header[0] & 0x08),
                     seq_flags=demo.SeqFlagsType.UNSEGMENTED,
                     seq_count=rng.randrange(1 << 14), guard_on=on,
                     block_data=rng.randrange(1 << 16) if on else None,
                     block_data2=rng.randrange(1 << 16) if on else None,
                     guard_end=rng.randrange(256))
    data = bytearray(p.to_bytes())
    if rng.random() < 0.2:  # one bit wrong
        data[rng.randrange(len(data))] ^= 1 << rng.randrange(8)
    return bytes(data)


def nested(rng) -> bytes:
    """A Nested body: rows, a row count and gap, extra rows, and words of a
    size mostly in range.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    count, gap = rng.choice([0, 1, 2, 3, rng.randrange(16)]), rng.randrange(16)
    size = rng.choice([0, 1, 2, 4, rng.randrange(8)])
    f = [(4, rng.randrange(16)) for _ in range(6)] + [(4, count), (4, gap)]
    for i in range(min(count, 4)):
        if i:
            f.append((gap, 0))
        f += [(4, rng.randrange(16)) for _ in range(3)]
    f.append((8, size))
    f += [(8, rng.choice(b"ab\0")) for _ in range(3 * min(size, 4))]
    return bits([x for x in f if x[0]])


def framed(rng) -> bytes:
    """A Framed body: a section mostly of kind 2, a note, a bag of a size
    mostly at least its item's, and a tray.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    note = bytes(rng.choice(b"hi") for _ in range(rng.randrange(6)))
    carton = (note + b"\0" + bytes(6))[:6]
    bag = rng.choice([8, 16, 40, rng.randrange(64)])
    f = ([(4, rng.choice([2, 2, rng.randrange(16)])), (4, rng.randrange(16)),
          (8, rng.randrange(256))] + [(8, c) for c in carton])
    f += [(8, bag), (8, rng.randrange(256)), (max(bag - 8, 0), 0)]
    return bits([x for x in f if x[0]]) + rng.randbytes(4)


def upload(rng) -> bytes:
    """An Upload body: word count and tag size mostly in range.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([1, 2, 4, rng.randrange(6)])
    f = [(8, n)] + [(16, rng.randrange(1 << 16)) for _ in range(min(n, 5))]
    f += [(16, rng.randrange(1 << 16)) for _ in range(2)]
    size = rng.choice([1, 4, 8, rng.randrange(10)])
    tag = bytes(rng.choice(b"ab\0") for _ in range(rng.randrange(size + 2)))
    body = bytes([len(tag)]) + tag
    f += [(8, size)] + [(8, c) for c in body[:size]]
    return bits(f)


def wide_value(rng, n: int) -> int:
    """A raw field of ``n`` bits: zero, all ones, its sign bit alone (-0 or
    the most negative value), small, or random."""
    return rng.choice(
        [0, (1 << n) - 1, 1 << (n - 1), (1 << (n - 1)) - 1, rng.randrange(1000),
         rng.getrandbits(n), rng.getrandbits(n)])


def bcd_digits(rng, digits: int, width: int) -> int:
    """BCD digits in ``width`` bits each; now and then one isn't.

    Args:
        rng:    The random number generator.
        digits: How many digits.
        width:  Each digit's size in bits.

    Returns:
        The digits as one integer, the first most significant.
    """
    bad = rng.randrange(digits) if rng.random() < 0.1 else -1
    v = 0
    for i in range(digits):
        v = (v << width) | (rng.randrange(10) if i != bad
                            else rng.randrange(10, 1 << min(width, 4)))
    return v


def wide(rng) -> bytes:
    """A Wide body: integers of 65 to 128 bits, and some narrower.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    f = [(16, rng.randrange(1 << 16))]
    f += [(72, rng.choice([wide_value(rng, 72), 10**21, 10**21 + 1]))]
    f += [(n, wide_value(rng, n)) for n in (80, 65, 7, 100)]
    # Mostly within its ValidRange, which encoding checks.
    f += [(128,
           rng.choice([wide_value(rng, 128), 10**18, 10**18 + 1, 0]
                      + [rng.randrange(10**18)] * 4))]
    f += [(96, bcd_digits(rng, 24, 4)), (128, bcd_digits(rng, 16, 8))]
    f += [(n, wide_value(rng, n)) for n in (128, 128, 72, 72)]
    return bits(f)


def repeated(rng) -> bytes:
    """A Repeated body: a count mostly in range, RepWord now and then the
    value that brings RepAfter.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 3, 5, rng.randrange(8)])
    word = rng.choice([0x12345678, rng.getrandbits(32)])
    f = [(8, n), (32, word)] + [(4, rng.randrange(16)) for _ in range(n)]
    f += [(8, rng.randrange(256)), (4, rng.randrange(16)),
          (8, rng.randrange(256))]
    return bits(f + [(8, rng.randrange(256))])


def tail(rng) -> bytes:
    """A Tail body: a count mostly in range, TailFlag 4 bits before the
    data, then often some bytes before TailSum and the last byte.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    n = rng.choice([0, 1, 3, 5, rng.randrange(8)])
    f = [(8, n), (8, rng.randrange(256)), (4, rng.randrange(16))]
    f += [(16, rng.randrange(1 << 16)) for _ in range(min(n, 5))]
    return (bits(f) + rng.randbytes(rng.choice([0, 0, 1, 3]))
            + rng.randbytes(3))


def set_limits(rng) -> bytes:
    """A SetLimits body: Both mostly 0 or 1, LimitKind mostly 7.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    both = rng.choice([0, 1, 1, rng.randrange(256)])
    out = bytes([both])
    for _ in range(2 if both == 1 else 1):
        out += bytes([rng.choice([7] * 9 + [rng.randrange(256)])])
        out += rng.randbytes(4)
    return out


def vary_end(rng) -> bytes:
    """Makes a VaryEnd body: its counts and sizes mostly in range, and
    VaryBox mostly big enough for what ends it.

    Args:
        rng: The random number generator.

    Returns:
        The body.
    """
    count = rng.choice([0, 1, 2, 3, 4] * 3 + [rng.randrange(8)])
    blen = rng.choice([0, 1, 2, 3, 4] * 3 + [rng.randrange(8)])
    box = rng.choice([blen + 1] * 6 + [blen + 2, blen + 3, rng.randrange(8)])
    tlen = rng.choice([0, 1, 2, 3, 4] * 3 + [rng.randrange(8)])
    text = bytes(rng.choice(b"abcxyz") for _ in range(tlen))
    return (bytes([count]) + rng.randbytes(8) + bytes([box, blen])
            + rng.randbytes(box) + bytes([tlen]) + text + rng.randbytes(1))


def raw_compared(rng) -> bytes:
    """Makes a random RawCompared body: values mostly near the raw values
    its include conditions compare, then the fields those conditions
    include, and RawSeven when the raw RawCount is 7.

    Args:
        rng: The random number generator.

    Returns:
        The body's bytes.
    """
    count = rng.choice([7, 7, 99, 100, 101, rng.randrange(256)])
    level = rng.choice([63, 64, 64, 65, rng.randrange(256)])
    gain = rng.choice([1.0, 1.5, 2.0, -3.0, rng.uniform(-4, 4)])
    gain = struct.unpack(">f", struct.pack(">f", gain))[0]
    on, alt = rng.choice([b"up", b"dn"]), rng.choice([b"up", b"dn"])
    flag = rng.choice([0, 1, 1, rng.randrange(256)])
    mode = rng.choice([0, 1, 2, 16, 20, 31, rng.randrange(256)])
    data = (bytes([count, level]) + struct.pack(">f", gain) + on + alt
            + bytes([flag, rng.randrange(256), mode]))
    held = [count >= 100, level == 64, gain > 1.5, on == b"up", flag == 1,
            count < level, on == alt, 16 <= mode <= 31, count == 7]
    for h in held:
        if h or rng.random() < 0.05:
            data += rng.randbytes(1)
    return data


def placed(rng) -> bytes:
    """Makes the body of a Placed packet: PlCount, then that many copies of
    PlacedEntry, each PlLen and PlGap, PlLen bytes of PlText ending at a
    zero byte, PlGap bits and PlTail, each copy starting where the last
    ends, which may be mid-byte.

    Args:
        rng: The random number generator.

    Returns:
        The bytes, the last padded with zero bits.
    """
    count = rng.choice([1, 2, 3, rng.randrange(8)])
    fields = [(8, count)]
    for _ in range(count):
        n, gap = rng.choice([0, 1, 3, 5]), rng.choice([0, 4, 8, 15])
        text = bytes(rng.choice(b"abc") for _ in range(max(n - 1, 0)))
        fields += [(4, n), (4, gap)]
        fields += [(8, b) for b in text + b"\0"[:n]]
        if gap:
            fields.append((gap, 0))
        fields.append((8, rng.randrange(256)))
    return bits(fields)


def placed_more(rng) -> bytes:
    """Makes the body of a PlacedMore packet: PmCount, then that many
    copies of PlacedMoreEntry, each PmSize and PmZipLen, PmBox of PmSize
    bytes, PmWord's halves around PmMid, PmLow, and PmZip, PmZipLen bytes
    each doubled on the wire, now and then not.

    Args:
        rng: The random number generator.

    Returns:
        The bytes.
    """
    count = rng.choice([1, 2, 3, rng.randrange(8)])
    out = bytes([count])
    for _ in range(count):
        size = rng.choice([1, 2, 4, rng.randrange(16)])
        zips = rng.choice([1, 1, 1, 1, 2])
        out += bytes([size << 4 | zips])
        out += bytes([rng.randrange(256)]) + bytes(max(size - 1, 0))
        out += rng.randbytes(2)
        zipped = bytes(b for b in rng.randbytes(zips) for _ in range(2))
        if rng.random() < 0.1:
            zipped = rng.randbytes(2 * zips)
        out += zipped
    return out


def outer(rng, b: bool) -> bytes:
    """Makes the body of an OuterA or OuterB packet: OutScale and OutCount
    (in OuterB, OutPad, OutCount, then OutScale), then OutCount copies of
    OutEntry, each OutTag, mostly OutScale, and OutScale bytes of OutVal.

    Args:
        rng: The random number generator.
        b:   Whether it is OuterB's.

    Returns:
        The bytes.
    """
    scale = rng.choice([1, 2, 6, rng.randrange(8)])
    count = rng.choice([1, 2, 3, rng.randrange(8)])
    out = (bytes([rng.randrange(256), count, scale]) if b
           else bytes([scale, count]))
    for _ in range(count):
        tag = scale if rng.random() < 0.9 else rng.randrange(256)
        out += bytes([tag]) + rng.randbytes(scale)
    return out


def cond_copies(rng) -> bytes:
    """Makes the body of a CondCopies packet: CcMode, mostly 2 or 0, and
    CcCount, then that many copies of CcEntry, each CcFlag, mostly 1 or
    0, CcExtra when CcFlag is 1, CcBonus when CcMode is 2, and CcTail.

    Args:
        rng: The random number generator.

    Returns:
        The bytes.
    """
    mode = rng.choice([0, 2, 2, rng.randrange(256)])
    count = rng.choice([1, 2, 3, rng.randrange(8)])
    out = bytes([mode, count])
    for _ in range(count):
        flag = rng.choice([0, 1, 1, rng.randrange(256)])
        out += bytes([flag])
        if flag == 1:
            out += bytes([rng.randrange(256)])
        if mode == 2:
            out += bytes([rng.randrange(256)])
        out += bytes([rng.randrange(256)])
    return out


def main() -> None:
    """Prints COUNT random packets, seeded with SEED, each as a line of
    ``tm`` or ``tc`` and its bytes in hex.

    Most are telemetry, of a random demo APID (or an unknown one), and the
    rest commands of a random opcode; most carry a body made for their
    type, and all have random bytes after.  Their packet length is then
    set by packet_length() unless it is already right, and now and then
    the packet is cut short.
    """
    rng = random.Random(int(sys.argv[1]))
    for _ in range(int(sys.argv[2])):
        keep = False  # whether the packet length is right as it is
        if rng.random() < 0.6:
            apid = rng.choice(
                [100, 100, 150, 200, 200, 250, 250, 260, 260, 270, 280, 290,
                 310, 320, 330, 340, 350, 360, 370, 380, 380, 390, 395, 395,
                 400, 400, 410, 420, 420, 430, 430, 440, 450, 460, 470, 475,
                 475, 480, 490, 500, 510, 520, 530, 550, 550, 560, 560, 565,
                 567, 567, 568, 569, 570, 570, 573, 574, 575, 580, 581, 581,
                 582, 583, 584, 585, 586, 587, 588, 589, 590, 591, 592, 593,
                 594, 594, 595, 595, 596, 596, 597, 597, 598, 598, 600, 600,
                 610, 610, 620, 620, 630, 630, 640, 640, 650, 650, 651, 651,
                 655, 655, 661, 661, 663, 662, 662, 664, 664, 665, 665, 666,
                 666, 667, 667, 668, 668, 669, 669, 670, 670, 671, 671, 672,
                 672, 690, 690, rng.randrange(1 << 11)])
            data = header(rng, 0, apid)
            if apid == 100 and rng.random() < 0.5:
                data += bytes([2, rng.randrange(128)])  # science mode, cool
            elif apid == 690 and rng.random() < 0.9:
                data += raw_compared(rng)
            elif apid == 664 and rng.random() < 0.8:
                # The text is placed from the packet's end: a length that
                # ends with the body puts it where it was written.
                data += vary_end(rng)
                keep = rng.random() < 0.5
                if keep:
                    data = with_length(data, len(data))
            elif apid == 200 and rng.random() < 0.7:
                data += (rng.randbytes(2)
                         + rng.choice([b"ORBIT\0\0\0", rng.randbytes(8)]))
                n = rng.randrange(34)
                data += bytes([n]) + bytes(rng.choice(b"abc \x00\x7f\xc3\xa9")
                                           for _ in range(n))
                if rng.random() < 0.8:
                    n = rng.randrange(17)
                    data += bytes(rng.choice(b"xyz\x01") for _ in range(n))
                    data += b"\0"
            elif apid == 250 and rng.random() < 0.8:
                data += samples(rng, data[0] & 0x08)
            elif apid == 260 and rng.random() < 0.8:
                data += targets(rng, data[0] & 0x08)
            elif apid == 270 and rng.random() < 0.8:
                data += dump(rng)
            elif apid == 280 and rng.random() < 0.8:
                data += log(rng)
            elif apid == 290 and rng.random() < 0.8:
                data += batches(rng)
            elif apid == 310 and rng.random() < 0.8:
                data += reply(rng)
            elif apid == 320 and rng.random() < 0.8:
                data += frame(rng)
            elif apid == 360 and rng.random() < 0.8:
                data += bits(
                    [(4, rng.choice([7, 7, rng.randrange(16)])) if i == 1
                     else (4, rng.randrange(16)) for i in range(4)])
                data += rng.randbytes(rng.choice([0, 1]))
            elif apid == 350 and rng.random() < 0.8:
                data += probe(rng)
            elif apid == 370 and rng.random() < 0.8:
                data += tally(rng)
            elif apid == 380 and rng.random() < 0.9:
                data += encodings(rng)
            elif apid == 410 and rng.random() < 0.9:
                # Times: the calibrated one mostly inside its spline, text
                # mostly ASCII.
                cal = rng.choice([rng.randrange(1001), rng.randrange(1 << 16)])
                text = bytes(rng.choice(b"0123456789-T:Z\xe9")
                             for _ in range(rng.randrange(21)))
                data += (rng.randbytes(7) + cal.to_bytes(2, "big")
                         + rng.randbytes(8) + text.ljust(20, b"\0")
                         + rng.randbytes(6))
            elif apid == 420 and rng.random() < 0.9:
                data += nested(rng)
            elif apid == 430 and rng.random() < 0.9:
                data += framed(rng)
            elif apid == 480 and rng.random() < 0.9:
                data, keep = guarded(rng, data), True
            elif apid == 400 and rng.random() < 0.9:
                body, whole = checked(rng, data)
                data = body if whole else data + body
                keep = whole
            elif apid == 390 and rng.random() < 0.9:
                # A calibration context mode, mostly 1 or 2, and the flag.
                data += bits(
                    [(8, rng.choice([1, 2, 2, rng.randrange(256)])),
                     (1, rng.randrange(2)), (16, rng.randrange(1 << 16))])
            elif apid == 395 and rng.random() < 0.9:
                # Steps beyond 40 fail without extrapolation, now and then.
                steps = rng.choice([rng.randrange(41), rng.randrange(256)])
                data += bits(
                    [(8, rng.randrange(256)), (8, rng.randrange(4)),
                     (1, rng.randrange(2))]
                    + [(8, rng.randrange(256)) for _ in range(3)] + [(8, steps)]
                    + [(8, rng.randrange(256)) for _ in range(2)])
            elif apid == 330 and rng.random() < 0.8:
                data += route(rng)
            elif apid == 475 and rng.random() < 0.9:
                # DwellByName: a parameter's name, mostly one of a few, then
                # bytes for its value and DwellEnd.
                name = rng.choice(["DwellTemp", "DwellVolt", "/Demo/DwellVolt",
                                   "Mode", "Rest", "Nothing", "Label",
                                   "".join(rng.choice("ab")
                                           for _ in range(rng.randrange(4)))])
                data += bytes([len(name)]) + name.encode()
                data += rng.randbytes(rng.choice([1, 2, 3, 5]))
            elif apid == 640 and rng.random() < 0.9:
                # OptZip: OptFlag mostly 0 or 1, ZipBlock's doubled bytes
                # when it is 1, mostly, and OptEnd.
                flag = rng.choice([0, 1, 1, rng.randrange(256)])
                data += bytes([flag])
                if flag == 1:
                    body = rng.randbytes(3)
                    data += (bytes(x for x in body for _ in range(2))
                             if rng.random() < 0.8 else rng.randbytes(6))
                data += rng.randbytes(rng.choice([1, 1, 0, 2]))
            elif apid == 650 and rng.random() < 0.9:
                # ZipRepeat: ZipCount mostly up to 3, then that many copies
                # of two bytes doubled, mostly, and OptEnd.
                n = rng.choice([0, 1, 2, 3, rng.randrange(256)])
                data += bytes([n])
                for _ in range(min(n, 3)):
                    body = rng.randbytes(2)
                    data += (bytes(x for x in body for _ in range(2))
                             if rng.random() < 0.9 else rng.randbytes(4))
                data += rng.randbytes(rng.choice([1, 1, 0, 2]))
            elif apid == 651 and rng.random() < 0.9:
                # ZipBitRepeat: ZipCount mostly up to 3, ZipBits mostly the
                # bits of every copy on the wire, then that many copies of
                # ZipN and its bytes, each doubled, mostly, and OptEnd.
                n = rng.choice([0, 1, 2, 3, rng.randrange(256)])
                size = rng.randrange(4)
                wire = rng.choice([16 * (1 + size)] * 4 + [rng.randrange(256)])
                data += bytes([n, wire])
                for _ in range(min(n, 3)):
                    box = bytes([size]) + rng.randbytes(size)
                    data += (bytes(b for x in box for b in (x, x))
                             if rng.random() < 0.9
                             else rng.randbytes(2 * len(box)))
                data += rng.randbytes(rng.choice([1, 1, 0, 2]))
            elif apid == 600 and rng.random() < 0.9:
                # ZipBlock: its bytes doubled on the wire, mostly.
                body = rng.randbytes(3)
                data += (bytes(x for x in body for _ in range(2))
                         if rng.random() < 0.8 else rng.randbytes(6))
                keep = rng.random() < 0.5
                if keep:
                    data = with_length(data, len(data))
            elif apid == 630 and rng.random() < 0.9:
                data += records(rng)
            elif apid == 620 and rng.random() < 0.9:
                data += stuffed(rng)
                keep = rng.random() < 0.5
                if keep:
                    data = with_length(data, len(data))
            elif apid == 610 and rng.random() < 0.9:
                data += rng.randbytes(5)
            elif apid == 590 and rng.random() < 0.9:
                # Two rows of a count mostly in range, TwoRows[1][2] often 9.
                n = rng.choice([0, 2, 3, 3, 5, rng.randrange(8)])
                cells = [rng.choice([9, rng.randrange(256)])
                         for _ in range(2 * min(n, 5))]
                data += bytes([n] + cells)
            elif apid == 580 and rng.random() < 0.9:
                data += bytes([rng.choice([0, 1, 1, rng.randrange(256)])])
                data += rng.randbytes(2)
            elif apid == 598 and rng.random() < 0.9:
                data += cond_copies(rng)
            elif apid in (596, 597) and rng.random() < 0.9:
                data += outer(rng, apid == 597)
            elif apid == 595 and rng.random() < 0.9:
                data += placed_more(rng)
            elif apid == 594 and rng.random() < 0.9:
                data += placed(rng)
            elif apid == 593 and rng.random() < 0.9:
                # RawAlCount, RawAlBlob, RawAlPair, RawAlLevel and
                # RawAlValid, near the raw values the alarms compare.
                data += bytes([rng.choice([100, 101, rng.randrange(256)])])
                data += rng.choice([bytes([1, 2, 3, 4]), rng.randbytes(4)])
                data += bytes([rng.choice([7, rng.randrange(256)])])
                data += rng.randbytes(3)
            elif apid == 592 and rng.random() < 0.9:
                # RawBlob, XorLen, XorVar and RawStamp, on the wire near
                # what is compared, then the hits.
                n = rng.choice([1, 2, 2, 4])
                data += rng.choice([bytes([1, 2, 3, 4]), rng.randbytes(4)])
                data += bytes([n])
                data += rng.choice([bytes([0x5B] * n), rng.randbytes(n)])
                data += rng.choice([bytes([0, 0, 3, 0xE8]), rng.randbytes(4)])
                data += rng.randbytes(3)
            elif apid == 591 and rng.random() < 0.9:
                # RawPair, RawList, RawVarN mostly at least 2, RawVarList,
                # RawNest, then the hits, raw values near those compared.
                near = [3, 5, 7, 9, 99, 100, rng.randrange(256)]
                k = rng.choice([1, 2, 2, 3])
                data += bytes(rng.choice(near) for _ in range(5))
                data += bytes([k])
                data += bytes(rng.choice(near) for _ in range(k + 4))
                data += rng.randbytes(5)
            elif apid == 589 and rng.random() < 0.9:
                # WideRawCal's 96-bit raw value about 2^64, then WideRawHigh.
                raw = rng.choice(
                    [1 << 64, 1 << 63, (1 << 64) - 1, rng.getrandbits(96)])
                data += raw.to_bytes(12, "big") + bytes([7])
                # WideRawSigned's signed 128-bit raw value about -2^100,
                # then WideRawLow.
                low = rng.choice([-(1 << 100), -(1 << 100) + (1 << 52),
                                  1 << 100, rng.getrandbits(127) - (1 << 126)])
                data += low.to_bytes(16, "big", signed=True) + bytes([9])
            elif apid == 588 and rng.random() < 0.9:
                # GapLen mostly at most 2, GapTray's four bytes, GapLast,
                # then GapLen bytes, mostly zeros.
                n = rng.choice([0, 1, 2, 2, 3, rng.randrange(6)])
                gap = rng.choice([bytes(n), rng.randbytes(n)])
                data += bytes([n]) + rng.randbytes(5) + gap
            elif apid == 587 and rng.random() < 0.9:
                # GpsTime about 2026-01-01, then GpsLate when it is past.
                t = 1451260818 + rng.randrange(-2, 3)
                data += struct.pack(">d", t) + bytes([7] * (t >= 1451260818))
            elif apid == 586 and rng.random() < 0.9:
                # ZipWire, then ZipN and its bytes, each doubled, then OptEnd.
                n = rng.randrange(6)
                box = bytes([n]) + rng.randbytes(n)
                data += (bytes([2 * len(box)])
                         + bytes(b for x in box for b in (x, x))
                         + rng.randbytes(1))
            elif apid == 585 and rng.random() < 0.9:
                # XorLen, mostly as many masked bytes as it says, then a byte.
                n = rng.choice([0, 1, 4, rng.randrange(256)])
                data += bytes([n]) + rng.randbytes(min(n, 12) + 1)
            elif apid == 584 and rng.random() < 0.9:
                # SizedRec copies of mostly 2 to 5 bytes, then two PadRec
                # copies with PrLen mostly at most 5.
                n = rng.choice([0, 1, 3, rng.randrange(6)])
                data += bytes([n])
                for _ in range(n):
                    size = rng.choice([2, 3, 5, rng.randrange(8)])
                    data += bytes([size]) + rng.randbytes(max(size - 1, 1))
                for _ in range(2):
                    k = rng.choice([0, 2, 5, rng.randrange(8)])
                    data += bytes([k]) + bytes(5)
            elif apid == 583 and rng.random() < 0.9:
                # Copies of TaggedTemp, whose RecKind is mostly 3.
                n = rng.choice([0, 1, 3, rng.randrange(8)])
                for _ in range(n):
                    data += bytes([rng.choice([3, 3, 3, rng.randrange(256)]),
                                   rng.randrange(256)])
            elif apid == 581 and rng.random() < 0.9:
                # OuterSized's members sized from outside it: OuterLen
                # bytes of Body, and Pick as OuterKind looks it up.
                n = rng.choice([0, 1, 3, rng.randrange(256)])
                sel = rng.choice([1, 2, 2, 0, rng.randrange(256)])
                data += bytes([n, sel]) + rng.randbytes(min(n, 8) + 4)
            elif apid == 570 and rng.random() < 0.9:
                data += tail(rng)
            elif apid == 560 and rng.random() < 0.9:
                data += repeated(rng)
            elif apid == 550 and rng.random() < 0.9:
                data += wide(rng)
            elif apid == 340 and rng.random() < 0.8:
                fixed = [bytes([1, 2]), bytes([0, 0]), bytes([2, 1])]
                data += rng.choice(fixed + [rng.randbytes(2)])
                data += rng.randbytes(rng.choice([0, 1, 2]))
            kind = "tm"
        else:
            data = header(rng, 1, rng.choice([300, 301, 302]))
            opcode = rng.choice(
                [1, 2, 3, 4, 4, 5, 6, 7, 8, 9, 10, 11, 11, 12, 12, 13, 13, 14,
                 15, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 22, 24, 24,
                 rng.randrange(256)])
            data += bytes([opcode])
            if opcode == 24 and rng.random() < 0.8:
                # Beacon: Beats, then a 76-bit pattern Beats times, 4 bits
                # apart, mostly the right one, then a byte.
                n = rng.choice([0, 1, 2, 3, rng.randrange(16)])
                val, nbits = n, 4
                for i in range(n):
                    if i:
                        val, nbits = val << 4, nbits + 4
                    beat = rng.choice(
                        [0x123456789ABCDEF0123, rng.getrandbits(76)])
                    val, nbits = (val << 76) | beat, nbits + 76
                val, nbits = (val << 8) | rng.randrange(256), nbits + 8
                data += val.to_bytes((nbits + 7) // 8, "big")
            elif opcode == 2 and rng.random() < 0.7:
                n = rng.randrange(16)
                data += (rng.randbytes(3) + n.to_bytes(2, "big")
                         + bytes(rng.choice(b"ab\xc3\xa9") for _ in range(n)))
            elif opcode == 4 and rng.random() < 0.8:
                data += upload(rng)
            elif opcode == 7 and rng.random() < 0.8:
                mode = rng.choice([0, 1, 2, rng.randrange(256)])
                data += bytes([mode]) + rng.randbytes({0: 0, 2: 3}.get(mode, 1))
            elif opcode == 10 and rng.random() < 0.8:
                last = rng.choice([1, 2, 3, 4, rng.randrange(8)])
                data += bytes([last]) + rng.randbytes(max(min(last, 4) - 1, 0))
            elif opcode == 9 and rng.random() < 0.8:
                lo, hi = rng.randrange(4), rng.randrange(4)
                data += bytes([lo, hi]) + rng.randbytes(2 if lo < hi else 0)
            elif opcode == 11 and rng.random() < 0.9:
                data += configure(rng)
            elif opcode == 13 and rng.random() < 0.9:
                # Arm: Force mostly 0 or 1, then Level when forced, then the
                # pattern, now and then wrong (decoding doesn't check it).
                force = rng.choice([0, 1, 1, rng.randrange(256)])
                data += bytes([force])
                if force == 1:
                    data += bytes([rng.randrange(256)])
                data += rng.choice([bytes.fromhex("a5" * 9 + "0a" + "5a" * 8
                                                  + "50"), rng.randbytes(19)])
            elif opcode == 12 and rng.random() < 0.9:
                # Eight digits and a Luhn check digit, mostly right.
                digits = "".join(rng.choice("0123456789") for _ in range(8))
                p = demo.Send(seq_count=1, digits=int(digits))
                body = p.to_bytes()[7:]
                if rng.random() < 0.3:
                    body = body[:4] + bytes([rng.randrange(256)])
                data += body
            elif opcode == 22 and rng.random() < 0.9:
                # Tailed: data, mostly whole bytes, and a float.
                data += rng.randbytes(rng.choice([0, 1, 3, 4, 9]))
                data += rng.choice(
                    [bytes.fromhex("3fc00000"), rng.randbytes(4)])
            elif opcode == 20 and rng.random() < 0.9:
                # Forward: a SetMode command, its length mostly right.
                data += (bytes.fromhex("112cc000")
                         + bytes([0, rng.choice([1, 1, 1, rng.randrange(4)]), 1,
                                  rng.randrange(3)]))
            elif opcode == 19 and rng.random() < 0.9:
                # SetManyLimits: a count mostly 1 to 4, LimitKinds mostly 7.
                n = rng.choice([1, 2, 4, rng.randrange(6)])
                data += bytes([n])
                for _ in range(min(n, 4)):
                    data += bytes([rng.choice([7] * 9 + [rng.randrange(256)])])
                    data += rng.randbytes(4)
            elif opcode == 18 and rng.random() < 0.9:
                data += set_limits(rng)
            elif opcode == 17 and rng.random() < 0.9:
                # SetWide: a 96-bit offset, mostly in its valid range when
                # re-encoded, and a 128-bit key.
                offset = rng.choice([wide_value(rng, 96), 10**18,
                                     (1 << 96) - 10**18, rng.randrange(100)])
                data += bits([(96, offset), (128, wide_value(rng, 128))])
            elif opcode == 8 and rng.random() < 0.8:
                n = rng.choice([1, 2, 4, rng.randrange(6)])
                data += (bytes([rng.randrange(3), n])
                         + rng.randbytes(2 * min(n, 4)))
            kind = "tc"
        data += rng.randbytes(rng.randrange(40))
        if not keep:
            data = packet_length(rng,
                                 demo.CCSDSPacketKind if kind == "tm"
                                 else demo.CCSDSCommandKind, data)
        if rng.random() < 0.1:
            data = data[: rng.randrange(len(data) + 1)]
        print(kind, data.hex() or "00")


if __name__ == "__main__":
    main()
