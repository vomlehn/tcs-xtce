"""Encode housekeeping Status packets described by housekeeping.xtce into one
stream, then walk the stream and decode them again, using the code tcs-xtce
generated into housekeeping.py.

A Status packet shows three things the generated code does:

* PacketLength holds the number of bytes after it, so packets stored one
  after another can be split apart. It is an ordinary field: this program
  sets it before encoding and checks it after decoding.
* Temperature, BusVoltage and HeaterPower are calibrated: the structure
  holds degrees, volts and watts, and the packet holds raw counts.
* HeaterPower is in the packet only when the heater is on.

The stream starts with the digest of housekeeping.xtce, so that whatever reads
it can check that it uses the same definition of a Status.  The Rust and
C/C++ versions of this program print identical output.  Run it in the
directory that holds housekeeping.xtce.
"""

import sys
from typing import NamedTuple, Optional

from tcsxtce import XtceError
from tcsxtce.packet import Codec, PacketError
from tcsxtce_parse.digest import digest_file_bytes

from housekeeping import Status


# The XTCE file that describes a Status, and the size of its digest.
XTCE = "housekeeping.xtce"
DIGEST_BYTES = 16


class Reading(NamedTuple):
    """A Status to encode, and the values decoding it must give: the nearest
    the calibrators can represent."""
    status: Status
    temperature: float
    bus_voltage: float
    heater_power: Optional[float]


def body_bytes(heater_on: bool) -> int:
    """Gives the bytes after PacketLength in a Status: what the program sets
    PacketLength to.

    Args:
        heater_on: Whether the heater is on, which brings HeaterPower.

    Returns:
        The number of bytes.
    """
    return 5 if heater_on else 3


def check_length(status: Status) -> Optional[str]:
    """Checks that a decoded Status's PacketLength gives the bytes its
    fields take.

    Args:
        status: The status.

    Returns:
        Why it doesn't, or None if it does.
    """
    want = body_bytes(status.heater_on)
    if status.packet_length == want:
        return None
    return (f"PacketLength is {status.packet_length}, but the fields after it "
            f"take {want} bytes")


def status(heater_on: bool, temperature: float, bus_voltage: float,
           heater_power: Optional[float] = None) -> Status:
    """Makes a Status, its PacketLength set from whether the heater is on.

    Args:
        heater_on:    Whether the heater is on.
        temperature:  The temperature, in degrees Celsius.
        bus_voltage:  The bus voltage, in volts.
        heater_power: The heater's power, in watts, or None.

    Returns:
        The Status.
    """
    return Status(packet_length=body_bytes(heater_on), heater_on=heater_on,
                  temperature=temperature, bus_voltage=bus_voltage,
                  heater_power=heater_power)


READINGS = [Reading(status(False, 21.53, 28.3), 21.5, 28.25, None),
            Reading(status(True, -12.25, 27.5, 4.5), -12.25, 27.5, 4.5),
            Reading(status(True, -20.01, 26.9, 12.74), -20.0, 26.875,
                    12.734375),
            Reading(status(False, 5.0, 28.0), 5.0, 28.0, None)]


def fail(msg: str) -> None:
    sys.exit(f"housekeeping: {msg}")


def try_encode(codec: Codec, status: Status) -> None:
    """Encodes a Status that must fail, and prints why it did.

    Exits with an error if it encodes.

    Args:
        codec:  The codec to encode with.
        status: The invalid Status.
    """
    try:
        with codec.encode(status) as view:
            fail(f"encoding {status.describe()} gave {bytes(view).hex()}")
    except PacketError as e:
        print(f"encode {status.describe()} -> error:{e.kind} ({e})")


def try_decode(codec: Codec, data: bytes, why: str) -> None:
    """Decodes bytes that must fail, the codec's or this program's check of
    PacketLength, and prints why they did.

    Exits with an error if they pass both.

    Args:
        codec: The codec to decode with.
        data:  The invalid packet.
        why:   What is wrong with it, for the output.
    """
    codec.load(data)
    try:
        decoded = codec.decode(Status)
    except PacketError as e:
        print(f"decode {data.hex()} ({why}) -> error:{e.kind} ({e})")
        return
    bad = check_length(decoded)
    if bad is None:
        fail(f"decoding {data.hex()} gave {decoded.describe()}")
    print(f"decode {data.hex()} ({why}) -> {bad}")


def main() -> None:
    """Writes the stream, reads it back, and shows what the code rejects.

    Exits with an error if any result isn't what it must be.
    """
    # The codec owns an input and an output buffer, both preallocated to
    # Status.MAX_BYTES (7) and reused for every packet.
    codec = Codec.for_packet(Status)
    try:
        digest = digest_file_bytes(XTCE)
    except (OSError, XtceError) as e:
        fail(f"{XTCE}: {e}")

    # The stream starts with the digest of the XTCE file.  Then encode each
    # reading and append it, as a recorder would store packets: one after
    # another, with nothing between them.
    stream = bytearray(digest)
    for r in READINGS:
        with codec.encode(r.status) as view:
            data = bytes(view)
        print(f"encode {r.status.describe()} -> {data.hex()}")
        stream += data
    print(f"stream: the XTCE digest, then {len(READINGS)} packets, "
          f"{len(stream)} bytes")

    # The stream's digest must be the digest of this program's XTCE file:
    # then it reads the packets as they were written.
    if bytes(stream[:DIGEST_BYTES]) != digest:
        fail(f"the stream's XTCE digest {stream[:DIGEST_BYTES].hex()} is not "
             f"{digest.hex()}, the digest of {XTCE}")
    print(f"XTCE digest: {digest.hex()}, the same on both sides")

    # Walk the packets. Each starts with PacketLength, the number of bytes
    # after it, so the packet is 2 + PacketLength bytes long.
    at = DIGEST_BYTES
    for r in READINGS:
        if len(stream) - at < 2:
            fail(f"the stream ends inside a packet at byte {at}")
        size = 2 + int.from_bytes(stream[at:at + 2], "big")
        packet = bytes(stream[at:at + size])
        codec.load(packet)
        decoded = codec.decode(Status)
        print(f"decode at {at}: {size} bytes -> {decoded.describe()}")
        bad = check_length(decoded)
        if bad is not None:
            fail(f"decoding at {at}: {bad}")
        want = status(r.status.heater_on, r.temperature, r.bus_voltage,
                      r.heater_power)
        if decoded != want:
            fail(f"decoded {decoded.describe()}, expected {want.describe()}")
        with codec.encode(decoded) as view:
            if bytes(view) != packet:
                fail(f"re-encoding {decoded.describe()} gave "
                     f"{bytes(view).hex()}, expected {packet.hex()}")
        at += size
    if at != len(stream):
        fail(f"{len(stream) - at} bytes after the last packet")

    # What the generated code rejects.
    try_encode(codec, status(True, 20.0, 28.0))
    try_encode(codec, status(False, 300.0, 28.0))
    first = DIGEST_BYTES
    on = bytes(stream[first + 5:first + 12])
    try_decode(codec, on[:4], "cut short")
    off = bytearray(stream[first:first + 5])
    off[1] += 1
    try_decode(codec, bytes(off) + b"\0", "PacketLength one too many")


if __name__ == "__main__":
    main()
