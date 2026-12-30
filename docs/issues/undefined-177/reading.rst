177. .. _reading-undefined-177:

     **A repeated entry located back from an end** (`undefined 177`_).
     An entry with a ``RepeatEntry`` whose count may be above 1 (a fixed
     count above 1, or one a value gives), located from its container's
     end or from the next entry, is refused by default, naming the entry
     and the issue (``--resolve-open repeat-back-location:reject``), as
     XTCE says such a location gives the entry's end without saying which
     copy's. One whose fixed count is 1 is read alike by every reading,
     and isn't refused. ``repeat-back-location:last-copy`` places the end
     of the last copy there: the copies, with the ``Offset`` gaps between
     them, are a run placed back from the location, as a value of an
     array type is. tcs-xtce 0 read every such entry so, a repeated
     included container among them, which ``repeat-back-location:tcsxtce-0``
     and ``all:tcsxtce-0`` give. ``repeat-back-location:first-copy``
     places the end of the first copy there, and the others follow it
     forward, each its gap after the one before. They must still end
     within their container, as any entries must: past the end of one of
     fixed size, the document is refused as invalid; from the end of a
     packet whose size varies, or from the next entry, they must fit
     within the location's distance, or the entry is refused. Under
     ``first-copy`` a copy's size must be fixed, and from the next entry
     or the end of a packet whose size varies so must the count, the gap
     and the distance; tcs-xtce refuses others as not yet supported. Both
     readings hold alike in the generated Rust, C and Python and in the
     run-time codec.
