/* echo-tree: reads a whole XTCE document into the tree of the library's C
 * structs, then echoes it by walking the tree, and checks that the echo
 * matches the document.
 *
 * xtce_read reads the document and gives its root, an
 * xtce_space_system_type holding every other element.  Nothing is echoed
 * while it reads; the walk afterwards echoes each element from its struct,
 * walking each child in turn, from the top of the tree down.
 * ../../echo-common/c/echo.c, which echo-callbacks shares, says what each
 * element type's echo holds.  The same file is built as C and as C++; the
 * Rust, C, C++ and Python versions write the same echo.
 *
 * usage: echo-tree FILE.xtce
 */
#include <stdio.h>
#include <string.h>
#include <tcsxtce.h>

#include "echo.h"

/** Gives a child's echo by walking the child.
 *
 * @param c     The walk's children.
 * @param v     The child.
 * @param walk  The walk for the child's type.
 * @param out   An empty piece, filled in with the child's.
 * @return      0, or -1 after writing why into c->error. */
static int walk_child(echo_children* c, const void* v, echo_walk walk,
                      echo_piece* out) {
        return walk(v, c, out);
}

/** Reads a document into a tree, then echoes it by walking the tree.
 *
 * @param input  The document's text.
 * @param len    Its length in bytes.
 * @param out    An empty text, filled in with the echo.
 * @param error  Where to write why it failed, ECHO_ERROR_SIZE bytes.
 * @return       0, or -1 after writing why into `error`. */
static int echo_tree(const char* input, size_t len, echo_text* out,
                     char* error) {
        xtce_parse_error err;
        echo_children c;
        echo_piece root;
        xtce_space_system_type* t = xtce_read(input, len, NULL, NULL, &err);
        if (!t) {
                echo_read_error(&err, error);
                return -1;
        }
        memset(&c, 0, sizeof c);
        memset(&root, 0, sizeof root);
        c.child = walk_child;
        int r = echo_space_system(t, &c, &root);
        if (r == 0)
                echo_document(&root, out);
        else
                snprintf(error, ECHO_ERROR_SIZE, "%s", c.error);
        echo_piece_free(&root);
        xtce_tree_free(t);
        return r;
}

int main(int argc, char** argv) {
        return echo_main(argc, argv, "echo-tree", echo_tree);
}
