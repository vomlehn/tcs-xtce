// Reads an XTCE document into libtcsxtce-parse's C tree, and writes the
// tree as XML again: what tests/cross_check.sh compares with the Rust and
// Python libraries.
// Usage: xtce_roundtrip INPUT [OUTPUT]   (writes to stdout without OUTPUT)
#include <fstream>
#include <iostream>

#include <tcsxtce.h>

/** Reads a document and writes it again.
 *
 * @param argc  The number of arguments.
 * @param argv  The arguments: the input file, and the output file if
 *              there is one.
 * @return      0 on success, 1 if the document can't be read or written,
 *              2 for a bad command line. */
int main(int argc, char** argv) {
        if (argc < 2 || argc > 3) {
                std::cerr << "usage: xtce_roundtrip INPUT [OUTPUT]\n";
                return 2;
        }
        auto xml = tcsxtce::Tree::read_file(argv[1]).and_then(
                [](const tcsxtce::Tree& t) { return tcsxtce::write(*t); });
        if (!xml) {
                std::cerr << argv[1] << ": " << xml.error().message()
                          << "\n";
                return 1;
        }
        if (argc == 3) {
                std::ofstream out(argv[2], std::ios::binary);
                out << *xml;
        } else {
                std::cout << *xml;
        }
        return 0;
}
