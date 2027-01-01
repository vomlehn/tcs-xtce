// An XTCE 1.2 RepeatEntry's Count (contradictory 15), which XTCE 1.3
// settles as the number of entries and the Element Description reads as
// the number of repeats after the first, XTCE 1.2's text fitting both:
// refused, the number of entries, or the number of repeats after the
// first, one being added to it as the document is converted to 1.3.
issue("repeat-count-12", &["reject", "count-all", "count-extra"])
