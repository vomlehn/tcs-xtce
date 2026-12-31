// Which characters a name may hold (contradictory 32): refused where
// the schema allows one the specification's text doesn't, or the
// schema's NameType, as tcs-xtce 0 read it.
was(
    "name-characters",
    &["reject", "permissive"],
    &["permissive"],
)
