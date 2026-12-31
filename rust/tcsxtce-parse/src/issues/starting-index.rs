// An array type's Dimension whose StartingIndex isn't 0 (ambiguous
// 7): refused, or an offset into the array, the dimension holding
// EndingIndex - StartingIndex + 1 elements, as tcs-xtce 0 read it.
was("starting-index", &["reject", "offset"], &["offset"])
