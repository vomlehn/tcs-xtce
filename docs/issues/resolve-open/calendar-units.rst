* - ``calendar-units``
  - ``reject``
  - A time encoded in ``days``, ``months`` or ``years``, alarm ranges
    in them, or an ``xs:duration`` with years, months or days, is
    rejected, as XTCE leaves their length to the system, warning of
    leap seconds and leap days (`incomplete 4`_).
* -
  - ``mean``
  - A day of 86,400 seconds, and the Gregorian calendar's mean month,
    2,629,746 seconds, and year, 365.2425 days. Source: tcs-xtce's
    own. It was the default before 1.0; ``tcsxtce-0`` takes it.
