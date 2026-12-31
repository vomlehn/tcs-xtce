// An xi:include in a SpaceSystem, which the Green Book (4.2.4-4.2.5)
// and the 1.3 schema (line 172) make available without saying which
// of XInclude's features apply (incomplete 5): refused, or XInclude
// 1.0's parse="xml" of a local file. tcs-xtce 0 refused it as an
// element the schema doesn't allow, which the pin tcsxtce-0 still
// gives.
issue("xinclude", &["reject", "xml"])
