// A form of an array's or an aggregate's JSON initialValue that Yamcs
// reads and the strict reading refuses (undefined 53): a boolean as
// one of its type's strings, a number spelling an enumeration's
// label, or an array of another size than its type's. Refused as
// unsupported, or as invalid by the strict reading, tcs-xtce 0's;
// --match-implementation json-initial:yamcs reads them.
was("json-initial", &["reject", "strict"], &["strict"])
