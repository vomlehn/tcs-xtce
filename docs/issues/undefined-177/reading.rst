177. .. _reading-undefined-177:

     **A repeated entry located back from an end** (`undefined 177`_).
     tcs-xtce places the end of the last copy of an entry with a
     ``RepeatEntry`` located from its container's end or from the next
     entry at the location: the copies, with the ``Offset`` gaps between
     them, are a run placed back from the location, as a value of an
     array type is, a repeated included container among them. They must
     still end within their container, as any entries must: past the end
     of one of fixed size, the document is refused as invalid; from the
     end of a packet whose size varies, or from the next entry, they must
     fit within the location's distance, or the entry is refused. It
     holds alike in the generated Rust, C and Python and in the run-time
     codec.

     Why no option: the specification and the schemas don't say which
     copy such a location places, and the Element Description settles it.
     Where an entry has a ``RepeatEntry`` and a location, the repeat is
     processed before the location, and "Any RepeatEntry should be
     treated as a single unit" (5.3.5, p. 5-8), as its example places a
     run of copies from ``containerStart`` as one block; the schema makes
     a backward location "the end of the entry" (``ReferenceLocationType``,
     XTCE 1.3 schema, line 830), which for that unit is the end of its
     last copy, and ``RepeatType``'s ``Offset`` reserves no gap after the
     last copy (line 5561). Placing the first copy there would split the
     unit. The section hedges its order of processing with "In general",
     and 5.3.2.3 (p. 5-6) lists location and repeat the other way round,
     but as a list, not as an order. tcs-xtce so follows the Element
     Description, as `Where the Element Description settles a point`_
     says. Earlier versions had a ``--resolve-open`` option for the point,
     ``repeat-back-location``, which refused such an entry by default;
     its reading ``last-copy``, tcs-xtce 0's, is what tcs-xtce now always
     does, and its reading ``first-copy`` is gone, as no implementation is
     known to read the point so.
