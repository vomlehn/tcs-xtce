119. .. _reading-undefined-119:

     **What a false** ``ValidityCondition`` **does** (`undefined 119`_).
     By default tcs-xtce refuses as unsupported a ``ValidityCondition``
     on a parameter that feeds what the readings below treat apart: its
     own alarm, an algorithm, another parameter's alarm context or
     ``ValidityCondition``, or a context calibrator's match. The refusal
     names the parameter and each of these
     (``--resolve-open validity-effect:reject``); with
     ``--skip-unsupported`` the condition alone is dropped, as one a
     packet can't evaluate is (see Validity conditions under
     `Supported XTCE`_).

     * ``validity-effect:no-alarm``, tcs-xtce 0's reading: a value whose
       condition doesn't hold has no alarm level, and the alarm monitor
       neither counts nor records that sample; everything else that
       reads it uses it as usual. ``validity-effect:tcsxtce-0`` and
       ``all:tcsxtce-0`` give it too.
     * ``validity-effect:mark-only``: the value is only reported invalid
       by ``validity()``, and its alarm is evaluated and counted as any
       other.
     * ``validity-effect:withhold``: as ``no-alarm``, and the value is
       absent to the algorithms, alarm contexts (``ContextMatch``) and
       other parameters' ``ValidityCondition`` that read it, as though
       the packet didn't hold it.
     * ``validity-effect:withhold-calibration``: as ``withhold``, and
       absent to context calibrators' matches too, in decoding and
       encoding alike, so the value calibrated takes the next
       calibrator, or its default.

     What an algorithm given a withheld value does is a second point,
     ``--resolve-open withheld-input``. Under ``withheld-input:reject``,
     the default, an algorithm given a value that a withhold reading may
     withhold is refused, naming the algorithm's output and the
     parameter; with ``--skip-unsupported`` the algorithm alone is
     dropped. Under ``withheld-input:absent`` it runs without the value,
     as when a packet doesn't hold it: a ``MathAlgorithm`` then has no
     output, and a ``CustomAlgorithm``'s function is given the input as
     absent. Under ``withheld-input:skip`` it doesn't run, and its
     outputs have no value. ``withheld-input`` matters only under the
     withhold readings.

     No reading withholds a value from what shapes decoding: an
     ``IncludeCondition``, ``RestrictionCriteria``, or a dynamic size or
     repeat count. The layout of a packet would then depend on a
     validity that may be decided only by values later in the same
     packet, and the result on an order of evaluation that XTCE doesn't
     define; this is not a reasonable reading.

     What a condition of another packet reads from the run-time codec's
     current value table (`reading-undefined-168`_) where a withhold
     reading may have withheld the value is a third point,
     ``--resolve-open withheld-across-packets``. Under
     ``withheld-across-packets:reject``, the default, such a condition
     is refused as unsupported when the mission is read, naming the
     parameter. Under ``withheld-across-packets:no-value`` a value whose
     ``ValidityCondition`` was found not to hold reads as no value yet,
     which the condition's ``no-value-yet-`` point decides
     (`reading-undefined-129`_); a value recorded unjudged, as a value
     the program sets is, is read as it is.
     ``withheld-across-packets:last-valid``, the latest value that was
     valid, which the table would keep beside the latest, is not
     implemented yet: giving it is an error until two questions of its
     own are settled, whether a value recorded unjudged counts as valid,
     and what an earlier instance reads. ``withheld-across-packets:tcsxtce-0``
     and ``all:tcsxtce-0`` give ``reject``.

     The withhold readings refuse, as unsupported, what they don't read
     yet: a value with a ``ValidityCondition`` given to another
     parameter's ``AlarmConditions`` or ``CustomAlarm``, or to a custom
     criterion (a ``CustomAlgorithm`` in a match), is a value that may
     not be there, which ``no-value-yet-alarm:reject`` and
     ``no-value-yet-criterion:reject``, the defaults, refuse (see
     `reading-undefined-129`_), their refusals offering ``no-alarm`` and
     ``mark-only``; and, under
     ``withhold-calibration``, a context calibrator's match that reads a
     value whose ``ValidityCondition`` can't be evaluated when the value
     is calibrated, such as one that reads a field decoded after it,
     whose refusal offers ``withhold``. ``ValidityCondition`` elements
     that read one another in a loop are a fatal error under both,
     naming each parameter of the loop. All the readings are tcs-xtce's
     own, applied alike in the generated Rust, C and Python and in the
     run-time codec.
