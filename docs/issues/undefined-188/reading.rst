188. .. _reading-undefined-188:

     **Which frames a fixed frame stream gives** (`undefined 188`_). By
     default tcs-xtce refuses, at run time, the stream input that would
     complete a frame whose sync marker was found in Search, Verify or
     Check rather than in Lock (``--resolve-open frames-given:reject``):
     the push fails with ``FrameOutsideLock``, naming the stream, the
     state and where the frame starts, and the stream takes nothing more.
     Under ``frames-given:locked-only`` the stream gives only the frames
     whose markers are found in Lock; under ``from-locking-frame`` it
     gives those and also each frame whose marker takes it into Lock from
     Verify or Check. Either way a frame whose marker is missed isn't
     given, and a stream a ``StreamRef`` feeds is given only the frames
     given. The marker Search finds doesn't count toward
     ``verifyToLockGoodFrames``: Verify needs that many good markers of
     its own after it, so where that is 1 the second marker found takes
     the stream into Lock, and its frame is the one
     ``from-locking-frame`` adds, the first frame not being given under
     any reading; where it is 0 the stream goes into Lock on the first
     marker found, whose frame is found in Lock and given under every
     reading (`reading-ambiguous-10`_). A reading that gives every frame found, those found
     outside Lock marked as not good, isn't offered yet: a frame's mark
     has no place in the runtimes' interfaces. tcs-xtce 0 gave the frames
     ``from-locking-frame`` gives and also the frame before each one whose
     marker took the stream into Lock from Verify or Check, with nothing
     to tell it from them, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse such an input too. The readings are applied
     alike in the generated Rust, C and Python and in the run-time codec:
     the ``FrameSpec`` of Rust, ``xtce_pk_frame_spec`` of C and
     ``FrameSync`` of Python carry them as ``frames_given``.
