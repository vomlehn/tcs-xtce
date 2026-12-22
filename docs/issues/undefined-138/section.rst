.. _undefined 138:

Undefined 138: What ``perContainerUpdate`` counts, and a rate with one bound
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``DefaultRateInStream`` and ``RateInStreamSet`` give how
often the container is expected in a stream, between a
``minimumValue`` and a ``maximumValue``, on a ``basis`` of
``perSecond`` or ``perContainerUpdate``. Nothing says what a
``perContainerUpdate`` rate counts the container's appearances against:
each update of the stream's frame container, of any container in the
stream, or of the container's parent. Both bounds are optional with no
default; reading a missing one as no bound needs no choice, as zero or
infinity would say the same. The schema says the rate "generally does
not affect the processing of the received containers", and the Element
Description that "the user defines the action taken".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RateInStreamType`` (line 794) and its annotation
  (line 796), its ``basis``, ``minimumValue`` and ``maximumValue``;
  ``BasisType`` (line 5851), whose annotation (line 5853) names
  ``perContainerUpdate`` without saying what it counts; a container's
  ``DefaultRateInStream`` (line 470) and ``RateInStreamSet`` (line 791).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``RateInStreamType`` (line 757) and
  ``BasisType`` (line 5468), ``DefaultRateInStream`` (line 433) and
  ``RateInStream`` (line 754).
* XTCE 1.1 specification: not addressed outside the reprinted schema.
* XTCE 1.1 schema: ``RateInStreamType`` (line 576), its ``basis`` with
  ``perContainerUpdate`` (line 584); ``DefaultRateInStream`` (line 296)
  and ``RateInStream`` (line 300).
* 660.1-G-2: 4.3.4.5, "DefaultRateInStream Element", p. 4-135: "The user
  defines the action taken"; 4.3.4.6, "RateInStreamSet Element", p.
  4-136. Neither says what is counted per update.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open rate-in-stream-basis``. See `Not implemented in the
manual <tcs-xtce.html#planned-undefined-138>`__.
