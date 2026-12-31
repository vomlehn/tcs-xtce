// A boolean value written in a document (ambiguous 8): refused where
// it is an xs:boolean and not one of the type's strings, or the other
// way round, or the two give it different values; or either form
// taken, as tcs-xtce 0 read it.
was("boolean-values", &["reject", "either"], &["either"])
