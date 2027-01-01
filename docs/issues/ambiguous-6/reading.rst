6. .. _reading-ambiguous-6:

   **Spline orders above 1** (`ambiguous 6`_). tcs-xtce interpolates each
   segment with the polynomial through its first point and those after it,
   and a point's ``order`` applies to the segment that starts at it (see
   Calibrators under `Supported XTCE`_), a reading of tcs-xtce's own for
   orders above 1. The readings differ on a spline with a segment of order
   above 1, which may also be drawn as one spline with continuity, or by
   least squares, as the schema's "quadratic fit" (XTCE 1.3 schema,
   ``SplinePointType``, line 5597) and the Element Description's "a
   quadratic spline" (4.3.2.2.6.2.4, p. 4-41) suggest. Other readings,
   such as a spline with continuity or a least-squares fit, can be added
   when a document needs one.

   By default tcs-xtce refuses a spline with a segment of order above 1 as
   unsupported (``--resolve-open spline-order:reject``); the reading
   above is ``spline-order:per-segment``, which ``spline-order:tcsxtce-0``
   and ``all:tcsxtce-0`` give too.

   Points whose orders differ among 0 and 1 are read alike under every
   reading, with no option: a point's order covers the segment from it to
   the next point, and the last point's order covers none. The schema
   says order 0 is flat "from the defined point (inclusive) to the next
   point (exclusive)" (XTCE 1.3 schema, ``SplinePointType``'s ``order``,
   line 5597), and only the same rule for order 1 gives every segment one
   order: were order 1 to cover the segment before its point, some
   segments would have two orders and others none. Earlier versions
   refused such a spline by default too, under ``spline-order:reject``.
