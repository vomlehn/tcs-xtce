// A reference path with a step that is a SpaceSystem's alias rather
// than its name (undefined 70), which XTCE doesn't say a path may
// use: refused as unsupported, as tcs-xtce 0 did, or, as the Green
// Book's note says aliases are not visible to references, naming
// nothing, so unresolved.
issue("system-alias-path", &["reject", "not-visible"])
