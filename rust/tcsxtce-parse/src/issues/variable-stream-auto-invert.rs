// An AutoInvert in a VariableFrameStream's SyncStrategy (undefined
// 186; the user, Q-349-1): XTCE counts badFramesToAutoInvert in
// frames while searching for a sync marker, and a variable stream has
// no frame length, no sync marker and no Verify state, and no reading
// has yet been found reasonable, so refused, the only resolution.
// tcs-xtce 0 ignored it, which no reading gives, so tcsxtce-0 refuses
// too.
issue("variable-stream-auto-invert", &["reject"])
