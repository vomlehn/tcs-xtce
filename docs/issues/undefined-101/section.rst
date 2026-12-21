.. _undefined 101:

Undefined 101: The first name of an absolute path
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A reference may be an absolute path, one that starts with ``/``, such
as ``/Sat/Bus/Voltage``, and XTCE says paths work "Unix-like", but
nothing says where an absolute path starts. Its first name may be the
name of the root SpaceSystem, the document's top element, so that
``/Sat/Bus/Voltage`` is ``Voltage`` in ``Bus`` within the root ``Sat``;
or ``/`` may itself stand for the root, as ``/`` is the top directory in
a Unix file system, so that the first name is that of a SpaceSystem
within the root, and the same path is ``Voltage`` in ``Bus`` within
``Sat`` within the root. Every absolute path that names something under
one reading names something else, or nothing, under the other. The
examples in the schema's annotations are relative paths, and the
Element Description has none that starts with ``/``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5: the '/' "is used as the SpaceSystem separator
  (Unix and HTTP style)".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358), its
  annotation (line 5360): paths have "similar meaning" to file system
  paths, with "three overall forms for name references:  absolute path,
  relative path and just the name"; nothing on where an absolute path
  starts.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (line 5011), its
  annotation (line 5013).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation
  (line 2761): "a Unix 'like' name referencing mechanism across the
  SpaceSystem Tree (e.g., SimpleSat/Bus/EPDS/BatteryOne/Voltage)"; no
  absolute path.
* 660.1-G-2: 3.3.1, "General", p. 3-2: "The path form may be relative or
  absolute."; 3.3.3.1, "General", p. 3-3: "'/', '.', and '..' are used to
  navigate through the hierarchy"; nothing on where an absolute path
  starts.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 101 in the manual
<tcs-xtce.html#reading-undefined-101>`__.
