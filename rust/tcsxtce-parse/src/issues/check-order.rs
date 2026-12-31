// The order the checks of one ErrorDetectCorrect are computed in,
// where one's bits hold another's field (undefined 140): refused
// where the readings may differ, that is, where a check's bits may
// hold the field of one that doesn't come before it both in the
// document and in the packet; the document's order, each computed
// with the fields of those before it filled in; the order of their
// fields, as tcs-xtce 0 computed them; or each over the data as it
// is sent.
was(
    "check-order",
    &["reject", "document-order", "field-order", "as-received"],
    &["field-order"],
)
