// A ParameterSet's ParameterRef, which includes a parameter defined
// in another SpaceSystem (undefined 69), and which, as the Element
// Description says, gives it its own name in the ParameterRef's
// SpaceSystem too: refused where that name is had already there, or
// the ParameterRef names what another includes; or the clash an issue
// in the document and the chain followed. tcs-xtce 0's reading, no
// effect on names, is gone.
issue("parameter-set-ref", &["reject", "also-here"])
