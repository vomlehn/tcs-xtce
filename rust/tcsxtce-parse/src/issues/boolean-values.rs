// A boolean Member's initialValue (ambiguous 8), where XTCE gives no
// form: refused where it is an xs:boolean and not one of the type's
// strings, or the other way round, or the two give it different values;
// or either form taken, as tcs-xtce 0 read every boolean. Elsewhere the
// schema gives the form: an xs:boolean in a comparison, an assignment,
// a NewValue and a Parameter's or Argument's initialValue, and one of
// the type's strings in the type's own initialValue.
was("boolean-values", &["reject", "either"], &["either"])
