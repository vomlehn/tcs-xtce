//! echo-tree: reads a whole XTCE document into the tree of the library's
//! structs, then echoes it by walking the tree, and checks that the echo
//! matches the document.
//!
//! `Document::from_bytes` reads the document and gives its root, a
//! `SpaceSystemType` holding every other element. Nothing is echoed
//! while it reads; the walk afterwards echoes each element from its
//! struct, walking each child in turn, from the top of the tree down.
//! `../../echo-common/echo.rs`, which echo-callbacks shares, says what
//! each element type's echo holds, and what the echo can't reproduce.
//!
//! usage: echo-tree FILE.xtce

use std::process::ExitCode;

use tcsxtce_parse::{Document, Pos, Result};

// Piece::kind is for echo-callbacks, which checks what it takes.
#[allow(dead_code)]
#[path = "../../../echo-common/echo.rs"]
mod echo;

use echo::{Children, Piece};

/// The walk over the tree: each child's echo is made by walking the
/// child.
struct Walk;

impl Children for Walk {
    fn child<T>(
        &mut self,
        _: Pos,
        v: &T,
        walk: fn(&T, &mut Self) -> Result<Piece>,
    ) -> Result<Piece> {
        walk(v, self)
    }
}

/// Reads a document into a tree, then echoes it by walking the tree.
///
/// # Arguments
///
/// * `input` - The document's text.
///
/// # Returns
///
/// The echo.
///
/// # Errors
///
/// An error if the document isn't valid XTCE, or holds an element the
/// example can't echo.
fn echo_document(input: &[u8]) -> Result<String> {
    let doc = Document::from_bytes(input)?;
    let root = echo::space_system(&doc.root, &mut Walk)?;
    Ok(echo::document(root))
}

fn main() -> ExitCode {
    echo::main("echo-tree", echo_document)
}
