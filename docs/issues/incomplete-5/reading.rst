5. .. _reading-incomplete-5:

   **XInclude** (`incomplete 5`_). By default tcs-xtce refuses every
   ``xi:include`` as unsupported, naming it, its file and line
   (``--resolve-open xinclude:reject``). Under ``xinclude:xml`` it reads
   XInclude 1.0 (W3C Recommendation, second edition, 15 November 2006)
   with ``parse="xml"`` of a local file, as `Including documents:
   XInclude`_ describes: an ``xi:include`` stands for a SpaceSystem, as
   only a SpaceSystem may carry the ``xml:base`` that XInclude puts on
   what it includes (the XTCE 1.3 schema, line 151; the Element
   Description, 4.2.5, p. 4-3), and is replaced by the document element
   of the file its ``href`` names, relative to the including file. What
   is included is its document element alone, not the comments and
   processing instructions around it, which carry no meaning; no
   ``xml:base`` is added to it, as nothing tcs-xtce reads uses one. The
   other parts of XInclude are refused as not supported. tcs-xtce 0
   refused an ``xi:include`` as an element the schema doesn't allow,
   which ``xinclude:tcsxtce-0`` and ``all:tcsxtce-0`` give too, with a
   message that says what it is; that isn't a reading of its own, as it
   differs from ``reject`` only in the kind of refusal.
