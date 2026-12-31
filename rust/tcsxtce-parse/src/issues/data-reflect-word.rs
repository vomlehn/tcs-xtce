// Under data-reflect:little-endian, the words whose bytes are put in
// order (incomplete 23): refused, the CRC's width, or the whole of
// the data covered.
issue("data-reflect-word", &["reject", "crc-width", "whole-data"])
