// How the JSON initialValue of an array of several dimensions is
// laid out (ambiguous 18): refused, or arrays inside arrays, the
// first dimension outermost, as Yamcs reads it.
issue("json-dimensions", &["reject", "nested"])
