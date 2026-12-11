"""What the Python versions of the echo examples, echo-callbacks and
echo-tree, share: the XML text an echoed element is written as, the walk
over each element type the sample holds, and the check that the echo
matches the input.  It is the Python form of ../echo.rs, which says what
the echo reproduces and what it writes in one fixed way; every language's
echo of a document is the same, byte for byte.

The walk for an element type writes the element's attributes and text,
and asks a children object, with a ``child(v, walk)`` method, for each
child element's echo: echo-tree's walks the child in turn, and
echo-callbacks's takes what the child's callback made.
"""

from __future__ import annotations

import enum
import sys
from dataclasses import dataclass, field
from typing import Any, Callable, Optional

from tcsxtce_parse.generated import NAMESPACE

# The XML declaration that starts the echo: the library doesn't keep the
# input's.
DECLARATION = '<?xml version="1.0" encoding="UTF-8"?>'

# The indentation of one level of nesting.
INDENT = "  "


class EchoError(Exception):
    """An element the examples can't echo, or a callback's echo that
    doesn't fit."""


@dataclass(slots=True)
class Piece:
    """An element echoed, all but its name, which its parent gives when it
    writes the element."""

    # The walk that made it, which echo-callbacks checks a piece against
    # when the parent's walk takes it.
    walk: Optional[Callable[..., Piece]] = None
    # The start tag's attributes, each written as ' name="value"'.
    attrs: str = ""
    # The element's text, escaped, if it has any.
    text: Optional[str] = None
    # Each child element, written whole, as at the top level.
    children: list[str] = field(default_factory=list)

    def attr(self, name: str, value: Any) -> Piece:
        """Adds an attribute if it was given, in the form the library
        writes it in.

        Args:
            name:  The attribute's name.
            value: Its value, or None if it wasn't given.

        Returns:
            The piece.
        """
        if value is not None:
            self.attrs += f' {name}="{escape(lexical(value), True)}"'
        return self

    def set_text(self, text: str) -> Piece:
        """Sets the element's text.

        Args:
            text: The text, as read, unescaped.

        Returns:
            The piece.
        """
        self.text = escape(text, False)
        return self

    def child(self, name: str, child: Piece) -> Piece:
        """Adds a child element.

        Args:
            name:  The child's element name.
            child: The child.

        Returns:
            The piece, with the child last.
        """
        self.children.append(child.write(name))
        return self

    def text_child(self, name: str, text: Optional[str]) -> Piece:
        """Adds a child element that holds only text, if it was given.

        Args:
            name: The child's element name.
            text: Its text, or None.

        Returns:
            The piece.
        """
        if text is not None:
            self.child(name, Piece().set_text(text))
        return self

    def write(self, name: str) -> str:
        """Writes the element, as at the top level: its children indented
        one level, with no newline after its end tag.

        Args:
            name: The element's name.

        Returns:
            The element's text.
        """
        start = f"<{name}{self.attrs}"
        if self.text is not None:
            return f"{start}>{self.text}</{name}>"
        if not self.children:
            return f"{start}/>"
        lines = [start + ">"]
        for c in self.children:
            lines.extend(INDENT + line for line in c.split("\n"))
        lines.append(f"</{name}>")
        return "\n".join(lines)


def lexical(value: Any) -> str:
    """Gives a value's XML lexical form, as the library writes it.

    Args:
        value: A string, enumeration, bool, int or float.

    Returns:
        The form.
    """
    if isinstance(value, enum.Enum):
        return str(value.value)
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, float):
        if value != value:
            return "NaN"
        if value in (float("inf"), float("-inf")):
            return "INF" if value > 0 else "-INF"
        return repr(value)
    return str(value)


def escape(text: str, attr: bool) -> str:
    """Escapes what XML needs escaped.

    Args:
        text: The text, unescaped.
        attr: Whether it is an attribute's value, in double quotes, which
              escapes '"' too.

    Returns:
        The escaped text.
    """
    text = text.replace("&", "&amp;").replace("<", "&lt;")
    text = text.replace(">", "&gt;")
    return text.replace('"', "&quot;") if attr else text


def new(walk: Callable[..., Piece]) -> Piece:
    """Starts the piece a walk makes.

    Args:
        walk: The walk.

    Returns:
        An empty piece.
    """
    return Piece(walk=walk)


def unsupported(name: str) -> EchoError:
    """Gives the error for an element the examples don't echo.

    Args:
        name: The element's name.

    Returns:
        The error.
    """
    return EchoError(f"the echo examples don't echo <{name}>; add it to "
                     "echo.py")


def space_system(v: Any, c: Any) -> Piece:
    """Echoes a SpaceSystem element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (new(space_system).attr("shortDescription",
                                v.short_description).attr("name",
                                                          v.name).attr(
             "type", v.system_type).attr("assetType",
                                         v.asset_type).attr(
             "operationalStatus", v.operational_status).attr(
             "xml:base", v.xml_base).text_child("LongDescription",
                                                v.long_description))
    if v.header is not None:
        p.child("Header", c.child(v.header, header))
    if v.telemetry_meta_data is not None:
        p.child("TelemetryMetaData", c.child(v.telemetry_meta_data, telemetry))
    for s in v.space_system:
        p.child("SpaceSystem", c.child(s, space_system))
    return p


def header(v: Any, c: Any) -> Piece:
    """Echoes a Header element.

    Args:
        v: The element.
        c: Where its children's echoes come from: it has none.

    Returns:
        The element's piece.
    """
    return (new(header).attr("version", v.version).attr(
                "date", v.date).attr(
                "classification",
                v.classification).attr(
                "classificationInstructions",
                v.classification_instructions).attr("validationStatus",
                                                    v.validation_status))


def telemetry(v: Any, c: Any) -> Piece:
    """Echoes a TelemetryMetaData element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = new(telemetry)
    if v.parameter_type_set is not None:
        p.child("ParameterTypeSet",
                c.child(v.parameter_type_set, parameter_types))
    if v.parameter_set is not None:
        p.child("ParameterSet", c.child(v.parameter_set, parameters))
    if v.container_set is not None:
        p.child("ContainerSet", c.child(v.container_set, containers))
    return p


def parameter_types(v: Any, c: Any) -> Piece:
    """Echoes a ParameterTypeSet element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.

    Raises:
        EchoError: A child is of a kind the examples don't echo.
    """
    walks = {"IntegerParameterType": integer_type,
             "FloatParameterType": float_type,
             "EnumeratedParameterType": enumerated_type}
    p = new(parameter_types)
    for item in v.items:
        if item.name not in walks:
            raise unsupported(item.name)
        p.child(item.name, c.child(item.value, walks[item.name]))
    return p


def units(v: Any, c: Any) -> Piece:
    """Echoes a UnitSet element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = new(units)
    for u in v.unit:
        p.child("Unit", c.child(u, unit))
    return p


def unit(v: Any, c: Any) -> Piece:
    """Echoes a Unit element.

    Args:
        v: The element.
        c: Where its children's echoes come from: it has none.

    Returns:
        The element's piece.
    """
    return (new(unit).attr("power", v.power).attr("factor",
                                                  v.factor).attr(
                "description", v.description).attr("form",
                                                   v.form).set_text(v.value))


def encoding(p: Piece, choice: Any, c: Any) -> Piece:
    """Adds the data encoding a parameter type gives, the choice of the
    integer, float and enumerated parameter types.

    Args:
        p:      The parameter type's piece.
        choice: Its choice of encoding, or None.
        c:      Where the encoding's echo comes from.

    Returns:
        The piece, with the encoding last.

    Raises:
        EchoError: The encoding is of a kind the examples don't echo.
    """
    walks = {"IntegerDataEncoding": integer_encoding,
             "FloatDataEncoding": float_encoding}
    if choice is None:
        return p
    if choice.name not in walks:
        raise unsupported(choice.name)
    return p.child(choice.name, c.child(choice.value, walks[choice.name]))


def integer_type(v: Any, c: Any) -> Piece:
    """Echoes an IntegerParameterType element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (
        new(integer_type).attr("shortDescription",
                               v.short_description).attr(
            "name", v.name).attr("baseType", v.base_type).attr(
            "initialValue", v.initial_value).attr("sizeInBits",
                                                  v.size_in_bits).attr(
            "signed", v.signed).text_child("LongDescription",
                                           v.long_description))
    if v.unit_set is not None:
        p.child("UnitSet", c.child(v.unit_set, units))
    return encoding(p, v.choice, c)


def float_type(v: Any, c: Any) -> Piece:
    """Echoes a FloatParameterType element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (new(float_type).attr("shortDescription",
                              v.short_description).attr("name",
                                                        v.name).attr(
             "baseType", v.base_type).attr("initialValue",
                                           v.initial_value).attr(
             "sizeInBits", v.size_in_bits).text_child("LongDescription",
                                                      v.long_description))
    if v.unit_set is not None:
        p.child("UnitSet", c.child(v.unit_set, units))
    return encoding(p, v.choice, c)


def enumerated_type(v: Any, c: Any) -> Piece:
    """Echoes an EnumeratedParameterType element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (new(enumerated_type).attr("shortDescription",
                                   v.short_description).attr(
             "name", v.name).attr("baseType", v.base_type).attr(
             "initialValue", v.initial_value).text_child("LongDescription",
                                                         v.long_description))
    if v.unit_set is not None:
        p.child("UnitSet", c.child(v.unit_set, units))
    p = encoding(p, v.choice, c)
    return p.child("EnumerationList", c.child(v.enumeration_list, enumerations))


def integer_encoding(v: Any, c: Any) -> Piece:
    """Echoes an IntegerDataEncoding element.

    Args:
        v: The element.
        c: Where its children's echoes come from: the examples echo none.

    Returns:
        The element's piece.
    """
    return (
        new(integer_encoding).attr("bitOrder", v.bit_order).attr(
            "byteOrder", v.byte_order).attr("encoding",
                                            v.encoding).attr(
            "sizeInBits", v.size_in_bits).attr("changeThreshold",
                                               v.change_threshold))


def float_encoding(v: Any, c: Any) -> Piece:
    """Echoes a FloatDataEncoding element.

    Args:
        v: The element.
        c: Where its children's echoes come from: the examples echo none.

    Returns:
        The element's piece.
    """
    return (new(float_encoding).attr("bitOrder", v.bit_order).attr(
                "byteOrder", v.byte_order).attr("encoding",
                                                v.encoding).attr(
                "sizeInBits", v.size_in_bits).attr("changeThreshold",
                                                   v.change_threshold))


def enumerations(v: Any, c: Any) -> Piece:
    """Echoes an EnumerationList element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = new(enumerations)
    for e in v.enumeration:
        p.child("Enumeration", c.child(e, enumeration))
    return p


def enumeration(v: Any, c: Any) -> Piece:
    """Echoes an Enumeration element.

    Args:
        v: The element.
        c: Where its children's echoes come from: it has none.

    Returns:
        The element's piece.
    """
    return (
        new(enumeration).attr("value", v.value).attr("maxValue",
                                                     v.max_value).attr(
            "label", v.label).attr("shortDescription", v.short_description))


def parameters(v: Any, c: Any) -> Piece:
    """Echoes a ParameterSet element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.

    Raises:
        EchoError: A child is of a kind the examples don't echo.
    """
    p = new(parameters)
    for item in v.items:
        if item.name != "Parameter":
            raise unsupported(item.name)
        p.child("Parameter", c.child(item.value, parameter))
    return p


def parameter(v: Any, c: Any) -> Piece:
    """Echoes a Parameter element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (new(parameter).attr("shortDescription",
                             v.short_description).attr(
             "name", v.name).attr("parameterTypeRef",
                                  v.parameter_type_ref).attr(
             "initialValue", v.initial_value).text_child("LongDescription",
                                                         v.long_description))
    if v.parameter_properties is not None:
        p.child("ParameterProperties",
                c.child(v.parameter_properties, properties))
    return p


def properties(v: Any, c: Any) -> Piece:
    """Echoes a ParameterProperties element.

    Args:
        v: The element.
        c: Where its children's echoes come from: the examples echo none.

    Returns:
        The element's piece.
    """
    return (new(properties).attr("dataSource", v.data_source).attr(
                "readOnly", v.read_only).attr("persistence", v.persistence))


def containers(v: Any, c: Any) -> Piece:
    """Echoes a ContainerSet element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = new(containers)
    for s in v.sequence_container:
        p.child("SequenceContainer", c.child(s, container))
    return p


def container(v: Any, c: Any) -> Piece:
    """Echoes a SequenceContainer element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.
    """
    p = (new(container).attr("shortDescription",
                             v.short_description).attr("name",
                                                       v.name).attr(
             "abstract", v.abstract).attr(
             "idlePattern", v.idle_pattern).text_child("LongDescription",
                                                       v.long_description))
    return p.child("EntryList", c.child(v.entry_list, entries))


def entries(v: Any, c: Any) -> Piece:
    """Echoes an EntryList element.

    Args:
        v: The element.
        c: Where its children's echoes come from.

    Returns:
        The element's piece.

    Raises:
        EchoError: A child is of a kind the examples don't echo.
    """
    p = new(entries)
    for item in v.items:
        if item.name != "ParameterRefEntry":
            raise unsupported(item.name)
        p.child("ParameterRefEntry", c.child(item.value, entry))
    return p


def entry(v: Any, c: Any) -> Piece:
    """Echoes a ParameterRefEntry element.

    Args:
        v: The element.
        c: Where its children's echoes come from: the examples echo none.

    Returns:
        The element's piece.
    """
    return (new(entry).attr("shortDescription",
                            v.short_description).attr("parameterRef",
                                                      v.parameter_ref))


def document(root: Piece) -> str:
    """Writes the whole document: the XML declaration, then the root
    element, with the XTCE namespace declared on it.

    Args:
        root: The root SpaceSystem element's piece.

    Returns:
        The document's text, ending in a newline.
    """
    root.attrs = f' xmlns="{NAMESPACE}"' + root.attrs
    return f"{DECLARATION}\n{root.write('SpaceSystem')}\n"


def without_comments(text: str) -> str:
    """Takes the comments out of a document, and each line that held only
    a comment: they are what the library doesn't keep.

    Args:
        text: The document.

    Returns:
        The document without its comments.
    """
    out = []
    rest = text
    while (start := rest.find("<!--")) >= 0:
        end = rest.find("-->", start)
        end = len(rest) if end < 0 else end + 3
        before, after = rest[:start], rest[end:]
        line_start = before.rfind("\n") + 1
        if not before[line_start:].strip() and after.startswith("\n"):
            out.append(before[:line_start])
            rest = after[1:]
        else:
            out.append(before)
            rest = after
    out.append(rest)
    return "".join(out)


def first_difference(input_: str, echo: str) -> Optional[
        tuple[int, Optional[str], Optional[str]]]:
    """Compares the echo with the input, line by line.

    Args:
        input_: The input, without its comments.
        echo:   The echo.

    Returns:
        None if they are the same, or where they first differ: the line
        number, the input's line and the echo's, each None past its end.
    """
    if input_ == echo:
        return None
    a = input_.splitlines(keepends=True)
    b = echo.splitlines(keepends=True)
    n = 0
    while True:
        x = a[n] if n < len(a) else None
        y = b[n] if n < len(b) else None
        n += 1
        if x != y:
            return n, x, y


def show(line: Optional[str]) -> str:
    """Shows a line in a message, as Rust's Debug format does.

    Args:
        line: The line, or None past the end.

    Returns:
        The line in double quotes, escaped, or "(nothing)".
    """
    if line is None:
        return "(nothing)"
    return ('"'
            + line.replace("\\", "\\\\").replace('"', '\\"').replace("\n",
                                                                     "\\n")
            + '"')


def main(program: str, echo: Callable[[bytes], str]) -> int:
    """Runs an echo example: reads the document named on the command line,
    echoes it, writes the echo to standard output, and compares it with
    the input, saying on standard error whether they match.

    Args:
        program: The example's name, for its messages.
        echo:    Echoes a document's text.

    Returns:
        0 if the echo matches the input; 1, after a message, if it
        doesn't, or the input can't be read or echoed.
    """
    if len(sys.argv) != 2:
        print(f"usage: {program} FILE.xtce", file=sys.stderr)
        return 1
    path = sys.argv[1]
    try:
        with open(path, "rb") as f:
            data = f.read()
        output = echo(data)
    except Exception as e:  # noqa: BLE001 - any failure is reported
        print(f"{program}: {path}: {e}", file=sys.stderr)
        return 1
    sys.stdout.write(output)
    diff = first_difference(without_comments(data.decode("utf-8")), output)
    if diff is None:
        print(f"{program}: the echo matches {path}, its comments aside",
              file=sys.stderr)
        return 0
    n, x, y = diff
    print(f"{program}: the echo differs from {path} at line {n} (counting "
          f"without comments):\n  input: {show(x)}\n  echo:  {show(y)}",
          file=sys.stderr)
    return 1
