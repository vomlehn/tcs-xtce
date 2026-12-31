// What a stream's inverted and its AutoInvert invert (undefined 29;
// the user, Q192): refused where the readings differ, a line code
// that decodes a bit from a change of level with inverted="true" or
// an AutoInvert; the levels before decoding; or the decoded bits.
// tcs-xtce 0 inverted the levels for inverted and the bits for
// AutoInvert, a mix no reading names, so tcsxtce-0 takes reject.
issue("invert-target", &["reject", "levels", "decoded-bits"])
