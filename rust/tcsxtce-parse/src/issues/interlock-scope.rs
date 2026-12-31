// Which SpaceSystem an inherited Interlock without scopeToSpaceSystem
// holds back (undefined 58): refused where the base is in another
// SpaceSystem, or the base's or the derived command's.
issue("interlock-scope", &["reject", "defining", "issuing"])
