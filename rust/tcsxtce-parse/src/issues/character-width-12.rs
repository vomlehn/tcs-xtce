// An XTCE 1.2 string type's characterWidth (undefined 180; the user,
// 2026-12-23, Q323, Q353 and Q354), where its encoding can code a
// character whose code point needs more bits than the width: refused;
// a hint about the engineering value's size, limiting nothing, as
// XTCE 1.3 reads it; or a limit on the characters a value may hold,
// which is not built yet. tcs-xtce 0 didn't read XTCE 1.2.
issue("character-width-12", &["reject", "hint", "limit"])
