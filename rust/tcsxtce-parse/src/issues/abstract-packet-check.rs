// A check of an abstract container that abstract-packet:pack makes a
// packet of its own, whose field only the containers derived from it
// place (undefined 178): refused; a packet that is the container alone
// failing to decode or encode, naming the check and its field; or such
// a packet read and written without the check, with a warning, as
// check-location:ignore reads a check that names no field.
issue(
    "abstract-packet-check",
    &["reject", "runtime-error", "ignore"],
)
