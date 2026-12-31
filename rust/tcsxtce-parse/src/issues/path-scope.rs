// A relative path not found from the SpaceSystem its reference is in
// (undefined 91): looked for from each enclosing SpaceSystem in turn,
// as Yamcs does, the default by the user's decision; naming only what
// it points to, as tcs-xtce 0 read it and the Element Description
// says; or refused where it is found from an enclosing one. One of
// REJECT_NOT_DEFAULT.
was("path-scope", &["upward", "exact", "reject"], &["exact"])
