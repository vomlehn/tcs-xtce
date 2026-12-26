.. _contradictory 13:

Contradictory 13: A context with no calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 says a context match may have an "empty context change", which replaces
the default with nothing, but a ``ContextCalibrator`` must have a
``Calibrator``; there is no way to write the empty change it describes for a
calibrator. The same annotation is on the ``ContextMatch`` of every
``ContextAlarm``, and there an empty change can be written, as an alarm's
content is all optional; that side is `contradictory 82`_'s.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContextMatchType`` (line 4712), its annotation (line
  4714): "It is also possible that a match can have an empty context
  change, in which case the default is replaced with nothing";
  ``ContextCalibratorType`` (line 4703) requires its ``Calibrator`` (line
  4709).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``ContextMatchType``'s annotation
  (lines 4438 and 4440) is only "A MatchCriteriaType used for Context
  selection"; ``ContextCalibratorType`` (line 4429) requires its
  ``Calibrator`` (line 4435).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``ContextCalibratorType`` (line
  2421) has no such annotation and requires its ``Calibrator`` (line
  2427).
* 660.1-G-2: not addressed; 3.4.3.7, "ContextMatch Element", p. 3-16,
  says contexts "describe when alarms or calibrations are active",
  without an empty one.
* 660.0-B-2: not addressed (its Annex A's XTCE 1.2 schema lacks the
  sentence).

`Undefined 94`_ is near it: an encoding with no default, where no
context matches.

tcs-xtce's reading: `contradictory 13 in the manual
<tcs-xtce.html#reading-contradictory-13>`__.

Why no option: no valid document can give a context calibrator without its
``Calibrator`` (XTCE 1.3 schema, line 4709), so none can rely on an empty change
for a calibrator; the alarm side is `contradictory 82`_'s.

Differences between XTCE versions that bear on it: `1213-052
<xtce-version-differences.html#v1213-052>`__.
