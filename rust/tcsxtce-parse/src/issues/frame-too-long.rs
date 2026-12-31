// A VariableFrameStream's frame longer than the largest container the
// stream holds, such as two frames joined where a flag between them was
// corrupted (undefined 193; the user, 2026-12-31, Q-long-1): cut to its
// first bits, as many as that container has, and decoded, the default
// by the user's decision; or refused at run time, at the input that
// completes it. tcs-xtce 0 dropped such a frame without a word, which no
// reading gives: the tcsxtce-0 pin gives reject. One of
// REJECT_NOT_DEFAULT.
was("frame-too-long", &["truncate", "reject"], &["reject"])
