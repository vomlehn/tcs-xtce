// Where an absolute path starts (undefined 101): refused where it
// names something, as the readings never name the same thing; its
// first name a root's, as tcs-xtce 0 read it; or that of a
// SpaceSystem within the root of the reference's own tree.
was(
    "absolute-path",
    &["reject", "root-named", "root-implied"],
    &["root-named"],
)
