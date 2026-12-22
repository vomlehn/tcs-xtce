/* Error text for the C and C++ examples: xtce_pk_error_message, with a
 * message that does not fit its buffer marked as cut short.
 *
 * xtce_pk_error_message works as snprintf does: it writes as much of the
 * message as the buffer holds and returns the length the whole message
 * needs, which is more than the buffer holds less one when the message was
 * cut.  A program that ignores the return value prints a message that stops
 * in the middle of a word with nothing to say so.  The examples include this
 * file, so that each one shows the check, and so that the check is written
 * once.
 *
 * The examples are built as C and as C++ from the same main.c, so this file
 * is written in the language both share.
 */
#ifndef XTCE_EXAMPLE_ERROR_TEXT_H
#define XTCE_EXAMPLE_ERROR_TEXT_H

#include <stdio.h>
#include <string.h>
#include <tcsxtce.h>

/** Writes an error's message into a buffer; if it does not fit, ends what
 * is written with a note that it was cut short and how many characters the
 * whole message has.
 *
 * Several threads may call it at once, each with its own buffer.
 *
 * @param e    The error to describe.
 * @param buf  Where to write the NUL-terminated text.
 * @param cap  The size of `buf`, at least 1.
 * @return     The length of the whole message, as xtce_pk_error_message
 *             returns it; more than `cap` less one if it was cut. */
static int example_error_text(const xtce_pk_error* e, char* buf, size_t cap) {
	char note[64];
	size_t n;
	int need = xtce_pk_error_message(e, buf, cap);

	if (need < 0 || (size_t)need < cap)
		return need;
	/* Cut: the note replaces the end of what fit, where it is read last.
	 * A buffer too small for the note gets as much of it as fits. */
	snprintf(note, sizeof note, "...[cut short: %d characters in all]",
		 need);
	n = strlen(note);
	if (n >= cap)
		n = cap - 1;
	memcpy(buf + cap - 1 - n, note, n);
	buf[cap - 1] = '\0';
	return need;
}

#endif /* XTCE_EXAMPLE_ERROR_TEXT_H */
