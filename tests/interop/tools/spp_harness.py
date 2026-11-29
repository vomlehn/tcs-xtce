"""Decodes test vectors with each Orders container using LASP's
space_packet_parser, for tests/interop: the values tcs-xtce gives with
--resolve-open's space_packet_parser resolutions must be the same.

Usage, with space_packet_parser installed (this tool is not part of
tcs-xtce and is not run by its tests):

    python3 spp_harness.py orders.xtce orders.vectors > orders.spp
"""
import sys

from space_packet_parser.xtce import definitions

CONTAINERS = ("BeMsb", "BeLsb", "LeMsb", "LeLsb")


def main(xtce_path: str, vectors_path: str) -> None:
    """Prints each container's decoding of each vector:
    ``<container> <hex>: <raw values in hex>``.

    Args:
        xtce_path:    The XTCE document.
        vectors_path: The vectors, one packet in hex per line.
    """
    defn = definitions.XtcePacketDefinition.from_xtce(xtce_path)
    with open(vectors_path) as f:
        vectors = [line.strip() for line in f if line.strip()]
    for c in CONTAINERS:
        names = []
        while f"{c}F{len(names)}" in defn.parameters:
            names.append(f"{c}F{len(names)}")
        for h in vectors:
            try:
                pkt = defn.parse_bytes(bytes.fromhex(h), root_container_name=c)
                vals = [format(int(pkt[n].raw_value), "x") for n in names]
                print(f"{c} {h}: {' '.join(vals)}")
            except Exception as e:  # report it, as Yamcs's harness does
                msg = f"{type(e).__name__}: {e}"
                print(f"{c} {h}: error {msg}".replace("\n", " "))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
