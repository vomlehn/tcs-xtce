# The tcs-xtce package's checks, which tcs-helpers' make-check.sh puts
# into its installation check, /opt/tcs/libexec/check/tcs-xtce: see
# check.sh.in there for the functions they call and $files.

# A document with one string in one container, examples/simple-string's,
# and two that are wrong: one naming a parameter it does not have, and one
# that is not whole XML.
cat > "$files/string.xtce" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="SimpleString">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <StringParameterType name="String8Type">
        <StringDataEncoding encoding="UTF-8">
          <SizeInBits>
            <Fixed>
              <FixedValue>64</FixedValue>
            </Fixed>
            <TerminationChar>00</TerminationChar>
          </SizeInBits>
        </StringDataEncoding>
      </StringParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Text" parameterTypeRef="String8Type"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="SimpleString">
        <EntryList>
          <ParameterRefEntry parameterRef="Text"/>
        </EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>
EOF
sed 's/parameterRef="Text"/parameterRef="Txet"/' "$files/string.xtce" \
	> "$files/unresolved.xtce"
printf '<SpaceSystem' > "$files/broken.xtce"

# The parser: its help, the code it writes in two languages, and its
# refusal of a reference to nothing. The string's size holds its
# terminator, which XTCE leaves open (undefined 12): it is read as
# examples/simple-string reads it.
check_tcs_xtce() {
	check_output tcs-xtce "--help" "usage: tcs-xtce" --help
	check tcs-xtce "parses a document into C" \
		"$files/string.xtce" "$files/string.h" --lang c \
		--resolve-open string-size-includes:counted-in
	check_file tcs-xtce "wrote the C header" "$files/string.h"
	check tcs-xtce "parses a document into Python" \
		"$files/string.xtce" "$files/string.py" --lang python \
		--resolve-open string-size-includes:counted-in
	check_file tcs-xtce "wrote the Python module" "$files/string.py"
	check_refusal tcs-xtce "refuses a reference to nothing" \
		"unresolved parameter reference 'Txet'" \
		"$files/unresolved.xtce" "$files/unresolved.h" --lang c
}

# The digest: the one the document above is known to have, which changes
# only if what it means does, and its refusal of what is not XML.
check_xtce_digest() {
	# The SHA-256 digest, in two halves to fit the line.
	want=e693c7bfca85bceaf4c5017154c26632
	want=${want}18d82958c141dec475f12c52472cbbc9
	check_output xtce-digest "digests a document" "$want" \
		"$files/string.xtce"
	check_refusal xtce-digest "refuses broken XML" \
		"unterminated start tag" "$files/broken.xtce"
}

# The editor, without a window: it reads a document as it opens one, and
# says what is wrong with one it cannot read.
check_tcs_xtcee() {
	check_output tcs-xtcee "--help" "usage: tcs-xtcee" --help
	check tcs-xtcee "reads a document" --check "$files/string.xtce"
	check_refusal tcs-xtcee "refuses broken XML" "broken.xtce:1: error" \
		--check "$files/broken.xtce"
}
