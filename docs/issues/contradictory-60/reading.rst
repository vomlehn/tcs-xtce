60. .. _reading-contradictory-60:

    **A message's container and its** ``BaseContainer`` (`contradictory 60`_).
    A message whose container has a ``BaseContainer`` is generated as a
    packet derived from that container, with its bases' entries and
    ``RestrictionCriteria``, as any container derived from it is.

    Why no option: the specification and the schema give a derived
    container its bases' entries and criteria (XTCE 1.3 specification,
    6.1.2.3.1, "BaseContainer", p. 14; schema, ``BaseContainerType``, line
    444), and the schema's ``ContainerRef`` annotation asks for a
    container that describes "an entire packet" (line 773; 1.2, line 736),
    which a container taken with its bases does. Naming a container that
    isn't the root is not invalid: the annotation says "should", and no
    ``appinfo`` rule refuses it. The Element Description says instead that
    a container's ``BaseContainer`` "should be ignored for Message"
    (660.1-G-2, 4.3.5, p. 4-155; 4.5.1, p. 4-182), which contradicts that
    meaning; where the Element Description contradicts the specification
    or the schema, the normative text wins, as the specification makes the
    schema normative (clause 2, p. 1). Earlier versions had a
    ``--resolve-open`` option for the point, ``message-container``, which
    refused such a message by default; its reading ``with-base``, tcs-xtce
    0's, is what tcs-xtce now always does.
