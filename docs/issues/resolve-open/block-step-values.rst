* - ``block-step-values``
  - ``reject``
  - A ``BlockMetaCommand``'s step that leaves an argument's value to an
    ``ArgumentAssignment`` or an ``initialValue`` is refused as
    unsupported (`undefined 60`_).
* -
  - ``any-source``
  - An argument's value comes from the step, an ``ArgumentAssignment``
    or its ``initialValue``. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: the Element Description
    (4.4.5.4.3, p. 4-180), whose values "may be specified".
* -
  - ``step-only``
  - The step gives every argument its value; one it leaves out is an
    issue. Source: the schema's ``BlockMetaCommandType``, whose values
    are "fully specified".
