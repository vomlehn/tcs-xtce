// Under data-reflect:little-endian, how a CRC's direction goes with
// its data's byte order (incomplete 23): refused, or the bytes put in
// order first and the direction then taken as written.
issue("data-reflect-direction", &["reject", "independent"])
