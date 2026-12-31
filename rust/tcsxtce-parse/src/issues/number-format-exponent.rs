// Scientific and engineering notation in a ToString's NumberFormat
// (undefined 125): refused where a type has either, or written as
// Java's DecimalFormat writes it, as 1.23E4.
issue("number-format-exponent", &["reject", "e-notation"])
