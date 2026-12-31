// Under data-reflect:little-endian, what is done with bits that don't
// fill a word (incomplete 23): refused, when the document is read if
// the bits covered are fixed and otherwise when the packet is;
// padded with zeros before or after them; or taken as they come.
issue(
    "data-reflect-tail",
    &["reject", "pad-front", "pad-back", "leave"],
)
