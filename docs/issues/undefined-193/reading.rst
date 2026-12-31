193. .. _reading-undefined-193:

     **A variable frame stream's frame too long for its containers**
     (`undefined 193`_). A frame between flags longer than the largest
     container the stream holds is cut to its first bits, as many as
     that container has, which are decoded, and the rest left out
     (``--resolve-open frame-too-long:truncate``), by default by the
     user's decision (2026-12-31), an exception to tcs-xtce's rule that
     the most restrictive reading is the default. Such a frame comes of
     a fault on the link, as where a corrupted flag joins two frames.
     Under ``frame-too-long:reject`` the stream input that completes it
     is refused at run time: the push fails with ``FrameTooLong``, naming
     the stream and the most bits a frame may have, and the rest of the
     bytes pushed are not taken. A frame exactly as long as the largest
     container is given whole under either. tcs-xtce 0 left such a frame out without a word,
     which no reading does, as a frame lost in silence can't be told
     from one never sent; ``tcsxtce-0`` and ``all:tcsxtce-0`` give
     ``reject``. The readings are applied alike in the generated Rust, C
     and Python and in the run-time codec: the ``FlagSpec`` of Rust,
     ``xtce_pk_flag_spec`` of C and ``FlagSync`` of Python carry them as
     ``too_long``.
