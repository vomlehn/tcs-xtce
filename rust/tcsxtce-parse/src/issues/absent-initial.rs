// A parameter with an initialValue in an entry a packet may leave out,
// such as one whose IncludeCondition doesn't hold (undefined 37):
// refused, or given no value by a packet that leaves it out, as
// tcs-xtce 0 read it, its initialValue only the value it starts with.
// The readings initial-value and last-value are planned.
was("absent-initial", &["reject", "absent"], &["absent"])
