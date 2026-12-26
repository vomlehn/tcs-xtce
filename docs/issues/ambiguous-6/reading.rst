6. .. _reading-ambiguous-6:

   **Spline orders above 1** (`ambiguous 6`_). tcs-xtce interpolates each
   segment with the polynomial through its first point and those after it,
   and a point's ``order`` applies to the segment that starts at it (see
   Calibrators under `Supported XTCE`_), a reading of tcs-xtce's own. The
   readings differ on a spline with a segment of order above 1, which may
   also be drawn as one spline with continuity, or by least squares, as
   the schema's "quadratic fit" (XTCE 1.3 schema, ``SplinePointType``,
   line 5597) and the Element Description's "a quadratic spline"
   (4.3.2.2.6.2.4, p. 4-41) suggest; and on one whose points' orders
   differ, where a point's own order may cover the segment after it or
   the one before. Splines of order 0 or 1 throughout are drawn alike by
   every reading. Other readings, such as a spline with continuity or a
   least-squares fit, can be added when a document needs one.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open spline-order:reject``); the reading
   above is ``spline-order:per-segment``, which ``spline-order:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
