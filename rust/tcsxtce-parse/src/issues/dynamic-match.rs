// A ContainerRefEntry to an abstract container others derive from
// (contradictory 22): refused, or the abstract container's entries
// and the first derived container in document order whose criteria
// hold, or every derived container whose criteria hold, laid over one
// another; the abstract container alone where none does.
issue("dynamic-match", &["reject", "first", "overlay"])
