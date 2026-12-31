// An operation of a MathOperation that XTCE leaves undefined, such as
// / by 0 (undefined 47): the value it gives fails at run time, or it
// gives its floating-point result, an infinity or NaN, as tcs-xtce 0
// gave it. No reject: nearly every operator is undefined for some
// operand, and only a value a packet holds relies on the point.
was(
    "undefined-arithmetic",
    &["runtime-error", "float-result"],
    &["float-result"],
)
