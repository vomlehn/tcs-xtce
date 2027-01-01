//! Checks that the text of a reason a `RunError::Unsupported` gives the
//! number of names a setting in the caller's terms, and that making and
//! writing it allocates nothing.

mod demo;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write;
use std::fs::File;
use std::path::PathBuf;
use tcsxtce_parse::dynxtce::{numbered, Mission, ReasonText, RunError};
use tcsxtce_parse::setting::Spelling;

/// Counts the allocations each thread makes.
struct Counting;

thread_local! {
    /// The allocations the thread has made so far: each test's own, so
    /// that tests running at once don't count one another's.
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: each function passes its arguments to the system allocator's,
// which keeps the promises GlobalAlloc asks for; counting touches only a
// thread-local cell.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Reads the demo mission, and has checking the alarms of the values a
/// meta-command sets refused, as `--resolve-open command-alarm-check`
/// refuses it by default, which names two settings.
///
/// # Returns
///
/// The mission and the refusal's reason number.
fn refused() -> (Mission, u32) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let m = Mission::read_from_with(
        numbered([File::open(path).unwrap()]),
        &demo::resolutions(),
    )
    .unwrap();
    let node = m.meta_command(m.top(), "/Demo/SetMode").unwrap();
    let e = m.set_alarms(node, &m.store(), |_, _, _| {}).unwrap_err();
    let RunError::Unsupported(w) = e else {
        panic!("{e:?}")
    };
    (m, w)
}

#[test]
fn a_reason_is_worded_in_the_callers_terms() {
    let (m, w) = refused();
    let library = m.reason(w).to_string();
    assert!(library.contains("Resolutions::parse"), "{library}");
    assert!(!library.contains('\u{1}'), "{library}");
    assert_eq!(m.reason_as(w, Spelling::Library).to_string(), library);
    // The setting that relaxes it, and the one in force.
    let spell = |spelling: Spelling, reading: &str| {
        let s = format!("command-alarm-check:{reading}");
        match spelling {
            Spelling::CommandLine => format!("--resolve-open {s}"),
            Spelling::C => format!("the resolve argument \"{s}\""),
            Spelling::Python => format!("resolve_open=[\"{s}\"]"),
            _ => format!("Resolutions::parse([\"{s}\"])"),
        }
    };
    for spelling in [Spelling::CommandLine, Spelling::C, Spelling::Python] {
        let got = m.reason_as(w, spelling).to_string();
        assert!(!got.contains("Resolutions::parse"), "{got}");
        let mut want = library.clone();
        for reading in ["on-set", "reject"] {
            let setting = spell(spelling, reading);
            assert!(got.contains(&setting), "{got}");
            want = want.replace(&spell(Spelling::Library, reading), &setting);
        }
        assert_eq!(got, want);
    }
}

#[test]
fn a_reason_is_made_and_written_without_allocating() {
    let (m, w) = refused();
    let mut buf = [0u8; 1024];
    let before = ALLOCS.with(Cell::get);
    let text: ReasonText<'_> = m.reason_as(w, Spelling::C);
    let mut room = Room {
        buf: &mut buf,
        len: 0,
    };
    write!(room, "{text}").unwrap();
    let len = room.len;
    let made = ALLOCS.with(Cell::get) - before;
    assert_eq!(made, 0, "{made} allocations");
    assert_eq!(&buf[..len], text.to_string().as_bytes());
}

/// A fixed buffer to write into.
struct Room<'b> {
    /// Where the text goes.
    buf: &'b mut [u8],
    /// The bytes written so far.
    len: usize,
}

impl Write for Room<'_> {
    /// Appends text, failing if it doesn't fit.
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        self.buf
            .get_mut(self.len..end)
            .ok_or(std::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
