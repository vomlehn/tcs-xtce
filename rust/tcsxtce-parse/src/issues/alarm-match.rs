// Whether a string alarm's matchPattern matches the whole string or
// a part of it (undefined 40): refused where the two differ, or the
// whole, as tcs-xtce 0 read it, or a part.
was("alarm-match", &["reject", "whole", "search"], &["whole"])
