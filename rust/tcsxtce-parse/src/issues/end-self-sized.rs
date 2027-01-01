// An entry whose size only decoding it tells, located from its
// container's end (undefined 28): refused. Reading it after the entry
// before it, ending short of the place, as after-previous did, is gone:
// the schema makes the place the entry's end.
issue("end-self-sized", &["reject"])
