#!/usr/bin/env python3
"""Writes pydoc's HTML page of every module of some Python packages.

make embedded-docs runs it, with the packages' directories on PYTHONPATH,
to make the Python documentation the design documents link: one page per
module, named as pydoc names them, such as tcsxtce.packet.html, with each
package's page, such as tcsxtce.html, linking its modules' pages.

    pydoc-pages.py OUT_DIR PACKAGE...
"""

import argparse
import importlib
import os
import pkgutil
import pydoc
import sys


def modules(package):
    """Lists a package and every module under it.

    Args:
        package: The package's name, such as tcsxtce.

    Returns:
        The names of the package and its modules, the package first.
    """
    top = importlib.import_module(package)
    under = pkgutil.walk_packages(top.__path__, package + ".")
    return [package] + sorted(m.name for m in under)


def write_pages(out_dir, packages):
    """Writes the page of each module of some packages.

    Args:
        out_dir:  The directory the pages are written to; made if missing.
        packages: The packages' names.
    """
    os.makedirs(out_dir, exist_ok=True)
    os.chdir(out_dir)
    for package in packages:
        for name in modules(package):
            pydoc.writedoc(name)


def main(argv):
    """Writes the pages the command line asks for.

    Args:
        argv: The command line's arguments, without the program's name.

    Returns:
        The exit status: 0.
    """
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("out_dir", help="where the pages are written")
    p.add_argument("packages", nargs="+", help="the packages documented")
    a = p.parse_args(argv)
    write_pages(a.out_dir, a.packages)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
