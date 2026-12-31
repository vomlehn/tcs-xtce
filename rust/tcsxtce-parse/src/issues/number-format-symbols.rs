// The characters a ToString's NumberFormat's text uses that XTCE
// leaves to the locale or doesn't give (undefined 124): the
// fraction's separator, the thousands groups, NaN and the infinities,
// the letters of hexadecimal digits and any mark of a base other than
// 10. Refused where a type's text can show one, or a period, a comma
// every three digits, NaN, INF and -INF, a to f and no mark.
issue("number-format-symbols", &["reject", "period-comma-lower"])
