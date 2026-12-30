* - ``v12-service-ref``
  - ``reject``
  - An XTCE 1.2 ``ServiceRef`` whose text names another service than its
    ``serviceRef`` attribute is refused as unsupported, as XTCE 1.2
    doesn't say which is meant. A text naming the attribute's service is
    read (`undefined 167`_).
* -
  - ``attribute-wins``
  - The ``serviceRef`` attribute names the service; the text is dropped, and
    the conversion reports it lost.
