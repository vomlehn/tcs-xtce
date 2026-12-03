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
        try {
                xtce::tree t = xtce::read_file(argv[1]);
                std::string xml = xtce::write(*t);
                if (argc == 3) {
                        std::ofstream out(argv[2], std::ios::binary);
                        out << xml;
                } else {
                        std::cout << xml;
                }
        } catch (const xtce::parse_error& e) {
                std::cerr << argv[1] << ": " << e.what() << "\n";
                return 1;
        }
        return 0;
}
