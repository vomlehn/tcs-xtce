//! The editor's windows, and what each thing done in them does.
//!
//! Everything the windows do is done through [`Session`]: an edit is made
//! into ops, the session makes them if the document's version allows them,
//! and every window is then drawn again from the documents.  Nothing a
//! window shows is kept anywhere but in the documents and in which rows are
//! open and selected, so no window can show something the document does
//! not say.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::codec;
use crate::convert::{convert, Answers, Outcome};
use crate::edit;
use crate::fetch::Missing;
use crate::find;
use crate::help;
use crate::make::Maker;
use crate::refs::{Kind, Loc};
use crate::schema::{TypeRef, Version};
use crate::session::{Change, Session};
use crate::settings;
use crate::tools;
use crate::transfer::{self, Place, RefNote};
use crate::tree::{Comment, Document, Element, Id, Node};
use crate::validate::{insertable, Severity};

slint::include_modules!();

/// What a row of the outline shows, which names it across redrawing.
#[derive(Debug, Clone, PartialEq, Eq)]
enum RowKey {
    /// An element or a comment, by its id.
    Node(Id),
    /// An element's value.
    Value(Id),
}

impl RowKey {
    /// The element or comment the row belongs to.
    ///
    /// # Returns
    ///
    /// Its id.
    fn id(&self) -> Id {
        match self {
            RowKey::Node(id) | RowKey::Value(id) => *id,
        }
    }
}

/// One document window.
struct Win {
    /// What names the window to its callbacks, which outlive any index.
    key: u64,
    /// The file of the document it shows, or `None` before one is opened.
    path: Option<PathBuf>,
    /// The window.
    window: DocWindow,
    /// The elements whose children are shown.
    open: HashSet<Id>,
    /// The selected element or comment, which the menus act on.
    selected: Option<Id>,
    /// The rows selected together, which a depth is dragged for.
    marked: Vec<RowKey>,
    /// What each row shows, and how deep it is, in the order shown, to
    /// find a row from its place.
    keys: Vec<(RowKey, i32)>,
    /// Attributes chosen to be added and not yet given a value, by their
    /// elements: shown as empty fields until set.
    adding: Vec<(Id, String)>,
    /// Usages being shown in place of the problems, with their documents,
    /// or empty to show the problems.
    usages: Vec<Loc>,
    /// How many times the outline has been asked to scroll to the
    /// selection, as going to an element asks: each ask is a change.
    reveals: i32,
}

/// A conversion being set up in its dialog.
struct Converting {
    /// The window whose document is converted.
    key: u64,
    /// The version it goes to.
    target: Version,
    /// The answers given so far.
    answers: Answers,
    /// What the last try did.
    outcome: Outcome,
    /// The dialog.
    dialog: ConvertDialog,
}

/// The editor: the session, its windows and dialogs, and its settings.
struct App {
    /// The open documents.
    session: Session,
    /// The document windows.
    wins: Vec<Win>,
    /// The last window key given out.
    last_key: u64,
    /// Whether autosave is on.
    autosave: bool,
    /// The settings file, or `None` without a home directory: see
    /// [`settings`].  The tests give one of their own.
    settings_file: Option<PathBuf>,
    /// The files opened or saved most recently, which File > Open Recent
    /// offers, as the settings file last gave them.
    recent: Vec<PathBuf>,
    /// The readings the parser is given, as Tools > Readings shows them:
    /// the command line's for this run, or the kept ones.
    readings: settings::Readings,
    /// Tools > Readings' dialog, while it is open.
    readings_dialog: Option<ReadingsDialog>,
    /// What Edit > Find was last asked to find, which Find next finds
    /// again: the editor's, not a window's, so that it can be looked for
    /// in each document of a mission in turn.
    finding: String,
    /// When a document was last changed, so autosave waits for a pause.
    last_change: Instant,
    /// Windows of text, kept so they stay open.
    texts: Vec<TextWindow>,
    /// Layout windows, kept so they stay open.
    layouts: Vec<LayoutWindow>,
    /// Tester windows and their codecs.
    testers: Vec<(TesterWindow, Arc<codec::Tester>)>,
    /// Questions being asked.
    asks: Vec<AskDialog>,
    /// Questions answered in words being asked.
    inputs: Vec<InputDialog>,
    /// The conversion being set up, if any.
    converting: Option<Converting>,
    /// The clipboard rows are cut and copied to.
    clip: Clip,
    /// The rows last cut, which pasting moves back rather than copies.
    cut: Option<Cut>,
    /// The text rows were last copied or cut as, and what the references
    /// in them named, so that a paste of that text keeps them naming it.
    copied: Option<(String, Vec<RefNote>)>,
}

/// The clipboard rows are cut and copied to: the desktop's, so that they
/// can be pasted in another program or come from one, and a copy kept
/// here, which is all the tests use.
struct Clip {
    /// Whether the desktop's clipboard is used; off in the tests, which
    /// must not touch the desktop.
    use_system: bool,
    /// The desktop's clipboard, once it has been opened.
    system: Option<arboard::Clipboard>,
    /// The text last put on it or read from it.
    text: String,
    /// The first element of that text and the namespace it declares, or
    /// why it cannot be pasted, kept so that the Edit menu can say where it
    /// may go without reading it again.
    head: Result<Option<(String, Option<String>)>, String>,
}

impl Clip {
    /// The desktop's clipboard, opened the first time it is wanted.
    ///
    /// # Returns
    ///
    /// The clipboard.
    ///
    /// # Errors
    ///
    /// Says why, if it cannot be used.
    fn system(&mut self) -> Result<&mut arboard::Clipboard, String> {
        if self.system.is_none() {
            // One that cannot be opened is not tried again: the copy kept
            // here is used from then on.
            match arboard::Clipboard::new() {
                Ok(c) => self.system = Some(c),
                Err(e) => {
                    self.use_system = false;
                    return Err(e.to_string());
                }
            }
        }
        Ok(self.system.as_mut().expect("opened above"))
    }

    /// Keeps a text, and what it starts with.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    fn keep(&mut self, text: &str) {
        self.text = text.to_string();
        self.head = transfer::head(text);
    }

    /// Puts text on the clipboard.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Errors
    ///
    /// Says why, if the desktop's clipboard could not take it; the text is
    /// kept here even so.
    fn set(&mut self, text: &str) -> Result<(), String> {
        self.keep(text);
        if !self.use_system {
            return Ok(());
        }
        self.system()?
            .set_text(text.to_string())
            .map_err(|e| e.to_string())
    }

    /// What the clipboard holds now.
    ///
    /// # Returns
    ///
    /// Its text: the desktop's if it can be read, else what was last put
    /// on it here.
    fn get(&mut self) -> String {
        if self.use_system {
            let now = self.system().ok().and_then(|c| c.get_text().ok());
            if let Some(t) = now {
                if t != self.text {
                    self.keep(&t);
                }
            }
        }
        self.text.clone()
    }
}

/// Rows that were cut, which pasting puts back as a move.
#[derive(Debug, Clone)]
struct Cut {
    /// The document they were cut from.
    path: PathBuf,
    /// The group of the cut in its history, which must still be its last
    /// change for the paste to undo it.
    group: u64,
    /// The text they were put on the clipboard as.
    text: String,
    /// The rows, as they were before the cut.
    roots: Vec<Id>,
}

/// The editor, shared among the callbacks.
///
/// Not Send or Sync, and on purpose: Slint's windows and models, which
/// the editor holds, may be used only on the thread that runs its event
/// loop, and the callbacks that share the editor are not Send, so it stays
/// on that thread, where an `Arc<Mutex<_>>` would gain nothing.  Work done
/// on another thread, such as a download, sends its result back.
type Shared = Rc<RefCell<App>>;

/// Opens the editor on files and runs it until its last window closes.
///
/// # Arguments
///
/// * `opening` - The files to open, the documents of one mission, and
///               any readings the command line gives in place of the
///               kept ones.
///
/// # Errors
///
/// Says why the windows could not be made, or the readings the command
/// line gives are not ones the parser takes.
pub fn run(opening: &crate::cli::Opening) -> Result<(), String> {
    let app = start(opening, settings::path())?;
    app.borrow_mut().clip.use_system = true;
    // Once a second: files changed on disk, and autosave or the recovery
    // copy once the person has paused.
    let timer = slint::Timer::default();
    let t_app = app.clone();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || tick(&t_app),
    );
    slint::run_event_loop_until_quit().map_err(|e| e.to_string())
}

/// Makes the editor and opens files in it, each in a window of its own,
/// or one empty window if none opens.  A file whose version's schema has
/// to be downloaded first opens once the person has agreed and it has
/// been.
///
/// # Arguments
///
/// * `opening`       - The files to open, the documents of one mission,
///                     and any readings given in place of the kept ones.
/// * `settings_file` - Where the settings are kept, or `None` where they
///                     cannot be: see [`settings`].
///
/// # Returns
///
/// The editor.
///
/// # Errors
///
/// The parser's message, if the readings the command line gives are not
/// ones it takes.
fn start(
    opening: &crate::cli::Opening,
    settings_file: Option<PathBuf>,
) -> Result<Shared, String> {
    let kept = settings::load(settings_file.as_deref());
    let readings = opening.readings(&kept.readings)?;
    // Kept readings the parser would refuse are kept as they are, and
    // said to be wrong, so that the person sees what to put right.
    let wrong = readings
        .resolutions()
        .err()
        .or_else(|| readings.allowed().err())
        .map(|e| {
            format!(
                "The readings kept in the settings are not ones tcs-xtce \
             takes: {e}.  Correct them in Tools > Readings."
            )
        });
    // References are resolved by the readings, or, where the parser would
    // refuse them, by its defaults, every issue reject.
    let mut session = Session::new();
    session.set_resolutions(readings.resolutions().unwrap_or_default());
    let app: Shared = Rc::new(RefCell::new(App {
        session,
        wins: Vec::new(),
        last_key: 0,
        autosave: kept.autosave,
        settings_file,
        recent: kept.recent,
        readings,
        readings_dialog: None,
        finding: String::new(),
        last_change: Instant::now(),
        texts: Vec::new(),
        layouts: Vec::new(),
        testers: Vec::new(),
        asks: Vec::new(),
        inputs: Vec::new(),
        converting: None,
        clip: Clip {
            use_system: false,
            system: None,
            text: String::new(),
            head: Err("the clipboard is empty".into()),
        },
        cut: None,
        copied: None,
    }));
    // An empty window first, which the first document opened takes, so
    // that a question about a download has the editor behind it.
    new_window(&app, None);
    for f in &opening.files {
        open_path(&app, PathBuf::from(f), None);
    }
    if let Some(w) = wrong {
        status_all(&app.borrow(), &w);
    }
    Ok(app)
}

/// Does what the editor does once a second.
///
/// # Arguments
///
/// * `app` - The editor.
fn tick(app: &Shared) {
    let changed = {
        let mut a = app.borrow_mut();
        let changed = a.session.look_at_disk();
        // What another program put on the clipboard decides where Paste
        // may put it.
        if a.clip.use_system {
            let before = a.clip.text.clone();
            if a.clip.get() != before {
                drop(a);
                refresh_all(app);
                a = app.borrow_mut();
            }
        }
        if a.last_change.elapsed() >= Duration::from_secs(2) {
            let on = a.autosave;
            let errs = a.session.tick(on);
            if let Some(e) = errs.first() {
                let e = e.clone();
                for w in &a.wins {
                    w.window.set_status(e.clone().into());
                }
            }
        }
        changed
    };
    for d in changed {
        let path = app.borrow().session.docs[d].path.clone();
        ask(
            app,
            &format!(
                "{} has been changed by another program.  Reload it, losing \
                 the changes made here (Undo brings them back), or keep the \
                 version here and write it over the other on the next save?",
                path.display()
            ),
            &["Reload", "Keep mine"],
            move |app, i| {
                let mut a = app.borrow_mut();
                if let Some(d) =
                    a.session.docs.iter().position(|o| o.path == path)
                {
                    if i == 0 {
                        if let Err(e) = a.session.reload(d) {
                            status_all(&a, &e);
                        }
                    } else {
                        a.session.keep_mine(d);
                    }
                }
                drop(a);
                refresh_all(app);
            },
        );
    }
    let a = app.borrow();
    for w in &a.wins {
        let dirty = doc_index(&a, w).is_some_and(|d| a.session.docs[d].dirty());
        w.window.set_dirty(dirty);
    }
}

/// Shows a message in every window's status line.
///
/// # Arguments
///
/// * `a`   - The editor.
/// * `msg` - The message.
fn status_all(a: &App, msg: &str) {
    for w in &a.wins {
        w.window.set_status(msg.into());
    }
}

/// The index in the session of a window's document.
///
/// # Arguments
///
/// * `a` - The editor.
/// * `w` - The window.
///
/// # Returns
///
/// The index, or `None` if the window shows no document.
fn doc_index(a: &App, w: &Win) -> Option<usize> {
    let p = w.path.as_ref()?;
    a.session.docs.iter().position(|o| &o.path == p)
}

/// Opens a file in a window of its own, offering its recovery copy if one
/// was left behind.  A file already open has its window brought forward.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `path` - The file.
///
/// # Errors
///
/// Says why the file could not be opened.
fn open_file(app: &Shared, path: PathBuf) -> Result<(), String> {
    let (d, recovery) = app.borrow_mut().session.open(&path)?;
    let doc_path = app.borrow().session.docs[d].path.clone();
    let existing = app
        .borrow()
        .wins
        .iter()
        .find(|w| w.path.as_ref() == Some(&doc_path))
        .map(|w| w.key);
    let key = match existing {
        Some(k) => k,
        None => {
            // A window showing nothing takes the document.
            let empty = app
                .borrow()
                .wins
                .iter()
                .find(|w| w.path.is_none())
                .map(|w| w.key);
            match empty {
                Some(k) => {
                    let mut a = app.borrow_mut();
                    let w = a.wins.iter_mut().find(|w| w.key == k).unwrap();
                    w.path = Some(doc_path.clone());
                    k
                }
                None => new_window(app, Some(doc_path.clone())),
            }
        }
    };
    let shown = doc_path.clone();
    if let Some(r) = recovery {
        ask(
            app,
            &format!(
                "The editor did not close cleanly last time {} was open, and \
                 kept changes that were not saved.  Take them (Undo gives \
                 back the file as it is), or leave them and remove the copy?",
                doc_path.display()
            ),
            &["Take the unsaved changes", "Leave them"],
            move |app, i| {
                let mut a = app.borrow_mut();
                if let Some(d) =
                    a.session.docs.iter().position(|o| o.path == doc_path)
                {
                    if i == 0 {
                        if let Err(e) = a.session.recover(d, &r) {
                            status_all(&a, &e);
                        }
                    } else {
                        let _ = std::fs::remove_file(&r.path);
                    }
                }
                drop(a);
                refresh_all(app);
            },
        );
    }
    {
        let mut a = app.borrow_mut();
        let root = a.session.docs[d].doc.root().id;
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            w.open.insert(root);
            if w.selected.is_none() {
                w.selected = Some(root);
                w.marked = vec![RowKey::Node(root)];
            }
        }
    }
    let note = remember(&mut app.borrow_mut(), &shown);
    refresh_all(app);
    status_of(app, key, &format!("Opened {}{note}", shown.display()));
    Ok(())
}

/// Makes a document window and connects its callbacks.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `path` - The file of the document it shows, if any.
///
/// # Returns
///
/// The window's key.
fn new_window(app: &Shared, path: Option<PathBuf>) -> u64 {
    let window = DocWindow::new().expect("the window can be made");
    window.on_titled(|base, path, width| {
        crate::title::titled(&base, &path, width).into()
    });
    let key = {
        let mut a = app.borrow_mut();
        a.last_key += 1;
        a.last_key
    };
    connect(app, &window, key);
    // Each new window a little below and right of the last, so that the
    // documents of a mission opened together are not stacked exactly.
    let n = app.borrow().wins.len() as f32;
    window
        .window()
        .set_position(slint::LogicalPosition::new(60.0 * n, 60.0 * n));
    window.show().expect("the window can be shown");
    app.borrow_mut().wins.push(Win {
        key,
        path,
        window,
        open: HashSet::new(),
        selected: None,
        marked: Vec::new(),
        keys: Vec::new(),
        adding: Vec::new(),
        usages: Vec::new(),
        reveals: 0,
    });
    refresh_all(app);
    key
}

/// Connects a window's callbacks.
///
/// # Arguments
///
/// * `app`    - The editor.
/// * `window` - The window.
/// * `key`    - The window's key.
fn connect(app: &Shared, window: &DocWindow, key: u64) {
    /// Connects a callback of no arguments to a function of the editor and
    /// the window's key.
    macro_rules! on {
        ($setter:ident, $f:expr) => {{
            let app = app.clone();
            window.$setter(move || $f(&app, key));
        }};
        ($setter:ident, $f:expr, $($arg:ident),+) => {{
            let app = app.clone();
            window.$setter(move |$($arg),+| $f(&app, key, $($arg),+));
        }};
    }
    on!(on_new_doc, new_doc);
    on!(on_open_doc, open_doc);
    on!(on_add_doc, open_doc);
    on!(on_save, save);
    on!(on_save_as, save_as);
    on!(on_close_doc, close_doc);
    on!(on_toggle_autosave, toggle_autosave);
    on!(on_open_recent, open_recent, path);
    on!(on_clear_recent, clear_recent);
    on!(on_exit, exit);
    on!(on_find, find);
    on!(on_find_next, find_next);
    on!(on_expand_all, expand_all);
    on!(on_collapse_all, collapse_all);
    on!(on_show_manual, show_manual);
    on!(on_show_about, show_about);
    on!(on_undo, |app, key| history(app, key, true));
    on!(on_redo, |app, key| history(app, key, false));
    on!(on_pick, pick, index, shift, ctrl);
    on!(on_mark_range, mark_range, from, to, add);
    on!(on_depth_to, depth_to, depth, opening);
    on!(on_toggle, toggle, id);
    on!(on_set_attr, set_attr, id, name, value);
    on!(on_remove_attr, remove_attr, id, name);
    on!(on_add_attr, add_attr, id, name);
    on!(on_follow, follow, id, name);
    on!(on_set_value, set_value, id, text);
    on!(on_set_comment, set_comment, id, text);
    on!(on_add_comment, add_comment);
    on!(on_insert, insert_decl, index);
    on!(on_insert_template, insert_template, index);
    on!(on_delete_selected, delete_selected);
    on!(on_cut, cut);
    on!(on_copy, copy);
    on!(on_paste, paste, place);
    on!(on_paste_here, paste_here);
    on!(on_drop_rows, drop_rows, index, place, copy, from);
    {
        let app = app.clone();
        window.on_drop_what(move |index, place, copy, from| {
            drop_what(&app, key, index, place, copy, from)
        });
    }
    on!(on_move_up, |app, key| move_selected(app, key, true));
    on!(on_move_down, |app, key| move_selected(app, key, false));
    on!(on_rename, rename);
    on!(on_find_usages, find_usages);
    on!(on_convert, start_convert, v);
    on!(on_load_source, load_source);
    on!(on_apply_source, apply_source, text);
    on!(on_show_layout, show_layout);
    on!(on_show_tester, show_tester);
    on!(on_compare, compare);
    on!(on_digest, digest);
    on!(on_show_readings, show_readings);
    on!(on_spec, spec);
    on!(on_pick_problem, pick_problem, id);
    let app2 = app.clone();
    window.window().on_close_requested(move || {
        close_doc(&app2, key);
        slint::CloseRequestResponse::KeepWindowShown
    });
}

/// Asks a question, and does something with the answer.
///
/// # Arguments
///
/// * `app`     - The editor.
/// * `message` - The question.
/// * `answers` - Up to three answers, as the buttons say them.
/// * `then`    - Called with the editor and the index of the answer.
fn ask(
    app: &Shared,
    message: &str,
    answers: &[&str],
    then: impl Fn(&Shared, usize) + 'static,
) {
    let d = AskDialog::new().expect("the dialog can be made");
    d.set_message(message.into());
    d.set_first(answers.first().copied().unwrap_or("OK").into());
    d.set_second(answers.get(1).copied().unwrap_or("").into());
    d.set_third(answers.get(2).copied().unwrap_or("").into());
    let a2 = app.clone();
    let weak = d.as_weak();
    d.on_chosen(move |i| {
        if let Some(d) = weak.upgrade() {
            let _ = d.hide();
        }
        then(&a2, i as usize);
    });
    let _ = d.show();
    app.borrow_mut().asks.push(d);
}

/// Asks for a word, and does something with it.
///
/// # Arguments
///
/// * `app`     - The editor.
/// * `message` - What is asked.
/// * `start`   - The answer to begin with.
/// * `then`    - Called with the editor and the answer, if one was given.
fn input(
    app: &Shared,
    message: &str,
    start: &str,
    then: impl Fn(&Shared, String) + 'static,
) {
    let d = InputDialog::new().expect("the dialog can be made");
    d.set_message(message.into());
    d.set_answer(start.into());
    let a2 = app.clone();
    let weak = d.as_weak();
    d.on_done(move |ok, text| {
        if let Some(d) = weak.upgrade() {
            let _ = d.hide();
        }
        if ok {
            then(&a2, text.to_string());
        }
    });
    let _ = d.show();
    app.borrow_mut().inputs.push(d);
}

/// Asks whether to download one of OMG's files, and if the answer is yes
/// downloads it on a thread of its own, so that the windows go on
/// working, and then does something with what was downloaded.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `m`     - The file to download.
/// * `fetch` - Downloads it, on the thread.
/// * `then`  - Called with the editor and what `fetch` gave, back on
///             the windows' thread, once the download has worked.  A
///             download refused or failed says why in the status lines
///             instead.
fn after_download<T: Send + 'static>(
    app: &Shared,
    m: Missing,
    fetch: impl FnOnce(&Missing) -> Result<T, String> + Send + 'static,
    then: impl FnOnce(&Shared, T) + 'static,
) {
    // The answer comes to a callback that may be called more than once,
    // and the download and what follows it are done once.  A RefCell, as
    // the callback and `then` stay on the windows' thread, as [`Shared`]
    // does.
    let pending = RefCell::new(Some((fetch, then)));
    let question = m.question();
    ask(app, &question, &["Download", "Cancel"], move |app, i| {
        let Some((fetch, then)) = pending.borrow_mut().take() else {
            return;
        };
        if i != 0 {
            status_all(&app.borrow(), &m.refused());
            return;
        }
        status_all(&app.borrow(), &format!("Downloading {}...", m.what));
        let (tx, rx) = std::sync::mpsc::channel();
        let m2 = m.clone();
        std::thread::spawn(move || {
            let _ = tx.send(fetch(&m2));
        });
        wait_for(app.clone(), rx, then);
    });
}

/// Waits, without stopping the windows, for a download's result, and
/// does something with it.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `rx`   - Where the download's thread sends its result.
/// * `then` - Called with the editor and what was downloaded.
fn wait_for<T: 'static>(
    app: Shared,
    rx: std::sync::mpsc::Receiver<Result<T, String>>,
    then: impl FnOnce(&Shared, T) + 'static,
) {
    match rx.try_recv() {
        Ok(Ok(got)) => then(&app, got),
        Ok(Err(e)) => status_all(&app.borrow(), &e),
        Err(std::sync::mpsc::TryRecvError::Empty) => {
            slint::Timer::single_shot(Duration::from_millis(100), move || {
                wait_for(app, rx, then)
            });
        }
        Err(std::sync::mpsc::TryRecvError::Disconnected) => status_all(
            &app.borrow(),
            "the download stopped without saying why; try again",
        ),
    }
}

/// Has the schemas of some versions read, asking before downloading any
/// that is not on this machine, and then does something that needs them.
///
/// # Arguments
///
/// * `app`      - The editor.
/// * `versions` - The versions.
/// * `then`     - Called with the editor once every schema is read; not
///                called if one is refused or cannot be had, which the
///                status lines say.
fn with_schemas(
    app: &Shared,
    versions: Vec<Version>,
    then: impl FnOnce(&Shared) + 'static,
) {
    let mut rest = versions.into_iter();
    while let Some(v) = rest.next() {
        match v.missing() {
            Err(e) => return status_all(&app.borrow(), &e),
            Ok(None) => {
                if let Err(e) = v.load() {
                    return status_all(&app.borrow(), &e);
                }
            }
            Ok(Some(m)) => {
                let rest: Vec<Version> = rest.collect();
                after_download(
                    app,
                    m,
                    move |m| v.download(m).map(|_| ()),
                    move |app, ()| with_schemas(app, rest, then),
                );
                return;
            }
        }
    }
    then(app);
}

/// Opens a file once its version's schema is read, asking first if that
/// has to be downloaded.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `path` - The file.
/// * `key`  - The window whose status line says why if it fails, or
///            `None` for every window's.
fn open_path(app: &Shared, path: PathBuf, key: Option<u64>) {
    // The version is read from the file here only to know which schema to
    // have; a file that cannot be read, or says no version, is opened
    // straight away, so that opening says what is wrong with it.
    let version = std::fs::read(&path)
        .ok()
        .and_then(|b| Document::from_bytes(&b).ok())
        .and_then(|d| Version::of_document(&d).ok());
    with_schemas(app, version.into_iter().collect(), move |app| {
        if let Err(e) = open_file(app, path) {
            match key {
                Some(k) => status_of(app, k, &e),
                None => status_all(&app.borrow(), &e),
            }
            if app.borrow().wins.iter().all(|w| w.path.is_none()) {
                eprintln!("{e}");
            }
        }
    });
}

/// Shows text in a window of its own.
///
/// # Arguments
///
/// * `app`     - The editor.
/// * `heading` - The window's title.
/// * `body`    - The text.
fn show_text(app: &Shared, heading: &str, body: &str) {
    let w = TextWindow::new().expect("the window can be made");
    w.set_heading(heading.into());
    w.set_body(body.into());
    let _ = w.show();
    app.borrow_mut().texts.push(w);
}

/// Draws every window again from the documents.
///
/// # Arguments
///
/// * `app` - The editor.
fn refresh_all(app: &Shared) {
    let mut a = app.borrow_mut();
    let keys: Vec<u64> = a.wins.iter().map(|w| w.key).collect();
    for k in keys {
        refresh(&mut a, k);
    }
}

/// Draws one window again from its document.
///
/// # Arguments
///
/// * `a`   - The editor.
/// * `key` - The window's key.
fn refresh(a: &mut App, key: u64) {
    let autosave = a.autosave;
    let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
        return;
    };
    let d = doc_index(a, &a.wins[wi]);
    let w = &a.wins[wi];
    w.window.set_autosave(autosave);
    let recent: Vec<SharedString> = a
        .recent
        .iter()
        .map(|p| p.display().to_string().into())
        .collect();
    w.window.set_recent(ModelRc::new(VecModel::from(recent)));
    w.window.set_reveal_asks(w.reveals);
    let Some(d) = d else {
        w.window
            .set_doc_title("No document: use File > Open or New".into());
        w.window.set_doc_path("".into());
        w.window
            .set_rows(ModelRc::new(VecModel::from(Vec::<Row>::new())));
        return;
    };
    let session = &a.session;
    let open = &session.docs[d];
    let doc = &open.doc;
    let problems = session.problems(d);
    // The worst problem in each element, marked on it and every element
    // it is in, so a closed row shows that something inside it is wrong.
    let mut worst: std::collections::HashMap<Id, Severity> = Default::default();
    for p in &problems {
        for at in doc.ancestry(p.id) {
            let e = worst.entry(at).or_insert(p.severity);
            *e = (*e).min(p.severity);
        }
    }
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    let w = &a.wins[wi];
    let shown = Shown {
        s: session,
        d,
        w,
        worst: &worst,
        problems: &problems,
    };
    shown.element(doc.root(), 0, &mut rows, &mut keys);
    let top_depth = keys
        .iter()
        .filter(|(k, _)| {
            w.marked.contains(k)
                && matches!(k, RowKey::Node(id) if doc.element(*id).is_some())
        })
        .map(|(_, depth)| *depth)
        .min()
        .unwrap_or(-1);
    let window = &w.window;
    window.set_doc_title(
        open.path
            .file_name()
            .map_or("?".into(), |n| n.to_string_lossy().to_string())
            .into(),
    );
    window.set_doc_path(open.path.display().to_string().into());
    let version = open.report.version.unwrap_or(Version::NEWEST);
    window.set_version(version.to_string().into());
    window.set_dirty(open.dirty());
    window.set_rows(ModelRc::new(VecModel::from(rows)));
    window.set_undo_label(session.undo_label(d).unwrap_or("").into());
    window.set_redo_label(session.redo_label(d).unwrap_or("").into());
    let others: Vec<SharedString> = Version::ALL
        .iter()
        .filter(|v| **v != version)
        .map(|v| v.to_string().into())
        .collect();
    window.set_other_versions(ModelRc::new(VecModel::from(others)));
    // The problems, or the usages being shown in their place.
    let rows: Vec<ProblemRow> = if w.usages.is_empty() {
        window.set_problems_title(
            format!(
                "Problems: {} error(s), {} warning(s)",
                problems
                    .iter()
                    .filter(|p| p.severity == Severity::Error)
                    .count(),
                problems
                    .iter()
                    .filter(|p| p.severity == Severity::Warning)
                    .count()
            )
            .into(),
        );
        problems
            .iter()
            .map(|p| ProblemRow {
                id: p.id as i32,
                severity: match p.severity {
                    Severity::Error => "error".into(),
                    Severity::Warning => "warning".into(),
                },
                text: format!(
                    "line {}: {}",
                    doc.line_of(p.id).unwrap_or(1),
                    p.message
                )
                .into(),
            })
            .collect()
    } else {
        w.usages
            .iter()
            .map(|l| {
                let o = &session.docs[l.doc];
                ProblemRow {
                    id: l.id as i32,
                    severity: "usage".into(),
                    text: format!(
                        "{} line {}",
                        o.path
                            .file_name()
                            .map_or("?".into(), |n| n.to_string_lossy()),
                        o.doc.line_of(l.id).unwrap_or(1)
                    )
                    .into(),
                }
            })
            .collect()
    };
    window.set_problems(ModelRc::new(VecModel::from(rows)));
    let sel = w.selected;
    window.set_top_depth(top_depth);
    window.set_has_element(sel.is_some_and(|id| doc.element(id).is_some()));
    window.set_is_comment(
        sel.is_some_and(|id| matches!(doc.node(id), Some(Node::Comment(_)))),
    );
    window.set_is_definition(
        sel.is_some_and(|id| {
            session.index.def_at(Loc { doc: d, id }).is_some()
        }),
    );
    window.set_inserts(ModelRc::new(VecModel::from(insert_choices(
        session, d, sel,
    ))));
    window.set_templates(ModelRc::new(VecModel::from(template_choices(
        session, d, sel,
    ))));
    // What the Edit menu's acts on several rows may do.
    let roots = acted(a, key).map(|(_, r)| r).unwrap_or_default();
    let w = &a.wins[wi];
    let doc = &a.session.docs[d].doc;
    let root = doc.root().id;
    w.window.set_can_copy(!roots.is_empty());
    w.window
        .set_can_delete(!roots.is_empty() && !roots.contains(&root));
    w.window
        .set_can_move(transfer::block(doc, &roots).is_some());
    for (place, set) in [
        (
            Place::Before,
            DocWindow::set_paste_before as fn(&DocWindow, bool),
        ),
        (Place::After, DocWindow::set_paste_after),
        (Place::Into, DocWindow::set_paste_into),
    ] {
        set(&w.window, paste_fits(a, d, w.selected, place));
    }
    // Rows no longer shown, closed or taken out, are no longer selected.
    let w = &mut a.wins[wi];
    w.marked.retain(|k| keys.iter().any(|(x, _)| x == k));
    let marked: Vec<i32> = keys
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| w.marked.contains(k))
        .map(|(i, _)| i as i32)
        .collect();
    w.window
        .set_first_marked(marked.first().copied().unwrap_or(-1));
    w.window
        .set_last_marked(marked.last().copied().unwrap_or(-1));
    w.keys = keys;
}

/// Whether what the clipboard holds may be pasted at a place beside or in
/// the selection, as Insert asks whether an element may go there.
///
/// # Arguments
///
/// * `a`     - The editor.
/// * `d`     - The document's index.
/// * `sel`   - The selected element or comment.
/// * `place` - Where, beside it or in it.
///
/// # Returns
///
/// True if the clipboard's first element may go there.
fn paste_fits(a: &App, d: usize, sel: Option<Id>, place: Place) -> bool {
    let Some(sel) = sel else {
        return false;
    };
    let o = &a.session.docs[d];
    let Some(version) = o.report.version else {
        return false;
    };
    let Ok(head) = &a.clip.head else {
        return false;
    };
    let Some((parent, at)) = transfer::place_of(&o.doc, sel, place) else {
        return false;
    };
    let local = match head {
        Some((_, Some(ns))) if ns != version.namespace() => return false,
        Some((local, _)) => Some(local.as_str()),
        None => None,
    };
    transfer::fits(&o.doc, &o.report, parent, at, local).is_ok()
}

/// What the outline is drawn from: the document, the window and the
/// problems found in it.
struct Shown<'a> {
    /// The session.
    s: &'a Session,
    /// The document's index.
    d: usize,
    /// The window, which says what is open, selected and being added.
    w: &'a Win,
    /// The worst problem in each element.
    worst: &'a std::collections::HashMap<Id, Severity>,
    /// The document's problems.
    problems: &'a [crate::validate::Problem],
}

impl Shown<'_> {
    /// Adds a row.
    ///
    /// # Arguments
    ///
    /// * `rows`  - The rows, added to.
    /// * `keys`  - What each row shows, added to.
    /// * `key`   - What this one shows.
    /// * `depth` - How deep it is.
    /// * `row`   - The row, whose index, depth, selection and marking are
    ///             filled in here.
    fn push(
        &self,
        rows: &mut Vec<Row>,
        keys: &mut Vec<(RowKey, i32)>,
        key: RowKey,
        depth: i32,
        row: Row,
    ) {
        let selected = matches!(key, RowKey::Node(id)
            if self.w.selected == Some(id));
        rows.push(Row {
            index: rows.len() as i32,
            depth,
            selected,
            marked: self.w.marked.contains(&key),
            ..row
        });
        keys.push((key, depth));
    }

    /// What is wrong with an element, or one of its attributes, as the
    /// part of its row that shows it.
    ///
    /// # Arguments
    ///
    /// * `id`   - The element.
    /// * `attr` - The attribute, or `None` for the element itself.
    ///
    /// # Returns
    ///
    /// A row giving only the problems' messages, joined, and the worst
    /// one's severity, "error" or "warning"; both empty if nothing is
    /// wrong.
    fn problem(&self, id: Id, attr: Option<&str>) -> Row {
        let found: Vec<_> = self
            .problems
            .iter()
            .filter(|p| p.id == id && p.attr.as_deref() == attr)
            .collect();
        let message = found
            .iter()
            .map(|p| p.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let severity = match found.iter().map(|p| p.severity).min() {
            Some(Severity::Error) => "error",
            Some(Severity::Warning) => "warning",
            None => "",
        };
        Row {
            problem: message.into(),
            problem_severity: severity.into(),
            ..Row::default()
        }
    }

    /// Makes the rows for an element, with its attributes, and, if it is
    /// open, its value and what is in it.
    ///
    /// # Arguments
    ///
    /// * `e`     - The element.
    /// * `depth` - How deep it is.
    /// * `rows`  - The rows, added to.
    /// * `keys`  - What each row shows, added to.
    fn element(
        &self,
        e: &Element,
        depth: i32,
        rows: &mut Vec<Row>,
        keys: &mut Vec<(RowKey, i32)>,
    ) {
        let o = &self.s.docs[self.d];
        // The checker gives a version, and found declarations, only if
        // it read the version's schema.
        let schema = o.report.version.map(Version::schema);
        let decl = o.report.decls.get(&e.id).copied();
        // What the schema says of the element, its attributes and whether
        // it holds a value.
        let mut doc = String::new();
        let mut decl_attrs = &[][..];
        let mut has_value = false;
        if let (Some(dc), Some(schema)) = (decl, schema) {
            let de = &schema.elements[dc];
            doc = de.doc.clone();
            match de.ty {
                TypeRef::Complex(ci) => {
                    let ct = &schema.complex[ci];
                    has_value = ct.text.is_some();
                    if doc.is_empty() {
                        doc = ct.doc.clone();
                    }
                    decl_attrs = &ct.attrs[..];
                }
                TypeRef::Simple(_) => has_value = true,
            }
        }
        // The attributes are in the element's own row, so opening it shows
        // only its value and what is in it.
        let has_kids = has_value
            || e.children
                .iter()
                .any(|c| matches!(c, Node::Element(_) | Node::Comment(_)));
        let open = self.w.open.contains(&e.id);
        let label = match e.get("name") {
            Some(n) => format!("{}  {n}", e.local()),
            None => e.local().to_string(),
        };
        // The attributes not given that may be, unless required or
        // chosen to be added: offered by the element's menu.
        let addable: Vec<SharedString> = decl_attrs
            .iter()
            .filter(|a| {
                e.get(&a.name).is_none()
                    && !a.required
                    && !self.w.adding.contains(&(e.id, a.name.clone()))
            })
            .map(|a| SharedString::from(a.name.as_str()))
            .collect();
        let in_cmd = o.doc.ancestry(e.id).iter().any(|a| {
            o.doc
                .element(*a)
                .is_some_and(|x| x.local() == "CommandMetaData")
        });
        // The attributes given, those required, and those chosen to be
        // added, so that an element shows only what it says; then those
        // the schema does not have, with what is wrong with them, so they
        // can be taken out.  What is wrong with each is said under the
        // row, after what is wrong with the element.
        let mut attrs = Vec::new();
        let mut problem = self.problem(e.id, None);
        let mut said = |name: &str, p: &Row| {
            if p.problem.is_empty() {
                return;
            }
            let line = format!("{name}: {}", p.problem);
            problem.problem = if problem.problem.is_empty() {
                line.into()
            } else {
                format!("{}; {line}", problem.problem).into()
            };
            if problem.problem_severity != "error" {
                problem.problem_severity = p.problem_severity.clone();
            }
        };
        for a in decl_attrs {
            if addable.iter().any(|n| n.as_str() == a.name) {
                continue;
            }
            let present = e.get(&a.name);
            let p = self.problem(e.id, Some(&a.name));
            said(&a.name, &p);
            // What the schema says of it, then whether it is required
            // and what it is when not given, which its box has no room
            // to say.
            let mut about = a.doc.clone();
            let mut more = |s: String| {
                if !about.is_empty() {
                    about.push_str("\n\n");
                }
                about.push_str(&s);
            };
            if a.required {
                more("Required.".to_string());
            }
            if let Some(d) = &a.default {
                more(format!("When not given: {d}."));
            }
            attrs.push(Attr {
                name: a.name.clone().into(),
                value: present.clone().unwrap_or_default().into(),
                choices: ModelRc::new(VecModel::from(
                    schema
                        .map(|s| s.enumeration(a.ty))
                        .unwrap_or_default()
                        .into_iter()
                        .map(SharedString::from)
                        .collect::<Vec<_>>(),
                )),
                doc: about.into(),
                problem_severity: p.problem_severity,
                required: a.required,
                present: present.is_some(),
                is_ref: Kind::of_attr(&a.name, e.local(), in_cmd).is_some(),
            });
        }
        for a in &e.attrs {
            if crate::validate::is_namespace_attr(&a.name)
                || decl_attrs.iter().any(|d| d.name == a.name)
            {
                continue;
            }
            let p = self.problem(e.id, Some(&a.name));
            said(&a.name, &p);
            attrs.push(Attr {
                name: a.name.clone().into(),
                value: a.value().into(),
                problem_severity: p.problem_severity,
                present: true,
                ..Attr::default()
            });
        }
        self.push(
            rows,
            keys,
            RowKey::Node(e.id),
            depth,
            Row {
                id: e.id as i32,
                kind: "element".into(),
                label: label.into(),
                tag: e.local().into(),
                attrs: ModelRc::new(VecModel::from(attrs)),
                doc: doc.into(),
                open,
                has_kids,
                choices: ModelRc::new(VecModel::from(addable)),
                mark: match self.worst.get(&e.id) {
                    Some(Severity::Error) => "error".into(),
                    Some(Severity::Warning) => "warning".into(),
                    None => "".into(),
                },
                ..problem
            },
        );
        if !open {
            return;
        }
        if has_value {
            self.push(
                rows,
                keys,
                RowKey::Value(e.id),
                depth + 1,
                Row {
                    id: e.id as i32,
                    kind: "value".into(),
                    label: "value".into(),
                    value: e.text().into(),
                    placeholder: "(empty)".into(),
                    doc: "The element's text.".into(),
                    ..Row::default()
                },
            );
        }
        for c in &e.children {
            match c {
                Node::Element(k) => self.element(k, depth + 1, rows, keys),
                Node::Comment(k) => self.push(
                    rows,
                    keys,
                    RowKey::Node(k.id),
                    depth + 1,
                    Row {
                        id: k.id as i32,
                        kind: "comment".into(),
                        label: "comment".into(),
                        value: k.text.clone().into(),
                        doc: "A comment.  It stays where it is, before the \
                              element after it, when the elements around \
                              it are edited."
                            .into(),
                        ..Row::default()
                    },
                ),
                _ => {}
            }
        }
    }
}

/// The elements that may be put in the selected element, at some place.
///
/// # Arguments
///
/// * `s`   - The session.
/// * `d`   - The document's index.
/// * `sel` - The selected element.
///
/// # Returns
///
/// One choice for each, in the schema's order.
fn insert_choices(s: &Session, d: usize, sel: Option<Id>) -> Vec<Choice> {
    let Some(id) = sel else {
        return Vec::new();
    };
    let o = &s.docs[d];
    let Some(e) = o.doc.element(id) else {
        return Vec::new();
    };
    let Some(version) = o.report.version else {
        return Vec::new();
    };
    let schema = version.schema();
    let n = e.elements().count();
    let mut seen = Vec::new();
    for at in 0..=n {
        for dc in insertable(&o.doc, &o.report, id, at) {
            if !seen.contains(&dc) {
                seen.push(dc);
            }
        }
    }
    seen.into_iter()
        .map(|dc| Choice {
            title: format!("{} in {}", schema.elements[dc].name, e.local())
                .into(),
            index: dc as i32,
            about: schema.elements[dc].doc.clone().into(),
        })
        .collect()
}

/// The ready-made parts that may be put in the selected element.
///
/// # Arguments
///
/// * `s`   - The session.
/// * `d`   - The document's index.
/// * `sel` - The selected element.
///
/// # Returns
///
/// One choice for each.
fn template_choices(s: &Session, d: usize, sel: Option<Id>) -> Vec<Choice> {
    let Some(e) = sel.and_then(|id| s.docs[d].doc.element(id)) else {
        return Vec::new();
    };
    tools::TEMPLATES
        .iter()
        .enumerate()
        .filter(|(_, t)| t.parent == e.local())
        .map(|(i, t)| Choice {
            title: t.title.into(),
            index: i as i32,
            about: t.about.into(),
        })
        .collect()
}

/// Makes a change to a window's document, saying in its status line why
/// not if it is refused, and draws every window again.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `label` - What the change is, for the Undo menu item.
/// * `make`  - Makes the change's ops from the session and the document's
///             index, or says why it cannot be made.
///
/// # Returns
///
/// Whether the change was made.
fn change(
    app: &Shared,
    key: u64,
    label: &str,
    make: impl FnOnce(&Session, usize) -> Result<Vec<Change>, String>,
) -> bool {
    let done;
    {
        let mut a = app.borrow_mut();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return false;
        };
        let Some(d) = doc_index(&a, w) else {
            return false;
        };
        let r = make(&a.session, d).and_then(|c| a.session.apply(c, label));
        done = r.is_ok();
        let msg = match r {
            Ok(()) => {
                a.last_change = Instant::now();
                format!("{label}: done")
            }
            Err(e) => e,
        };
        if let Some(w) = a.wins.iter().find(|w| w.key == key) {
            w.window.set_status(msg.into());
        }
    }
    refresh_all(app);
    done
}

/// The window's document's index and its selection.
///
/// # Arguments
///
/// * `a`   - The editor.
/// * `key` - The window's key.
///
/// # Returns
///
/// Both, if there is a document and a selection.
fn selection(a: &App, key: u64) -> Option<(usize, Id)> {
    let w = a.wins.iter().find(|w| w.key == key)?;
    Some((doc_index(a, w)?, w.selected?))
}

/// Makes a new document, asking where and in which version.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `_`   - The window's key; a new document has a window of its own.
fn new_doc(app: &Shared, _: u64) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("XTCE", &["xtce", "xml"])
        .set_file_name("mission.xtce")
        .save_file()
    else {
        return;
    };
    let labels: Vec<String> =
        Version::ALL.iter().map(|v| format!("XTCE {v}")).collect();
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    ask(
        app,
        "Which XTCE version is the new document in?",
        &refs,
        move |app, i| {
            let v = Version::ALL[i.min(Version::ALL.len() - 1)];
            let path = path.clone();
            with_schemas(app, vec![v], move |app| {
                let name = path.file_stem().map_or("mission".into(), |s| {
                    s.to_string_lossy().to_string()
                });
                let r = app.borrow_mut().session.create(&path, v, &name);
                match r {
                    Ok(d) => {
                        let p = app.borrow().session.docs[d].path.clone();
                        let _ = app.borrow_mut().session.save(d);
                        let _ = open_file(app, p);
                    }
                    Err(e) => status_all(&app.borrow(), &e),
                }
            });
        },
    );
}

/// Opens a document, asking which.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key, whose status line says why if it fails.
fn open_doc(app: &Shared, key: u64) {
    let Some(files) = rfd::FileDialog::new()
        .add_filter("XTCE", &["xtce", "xml"])
        .pick_files()
    else {
        return;
    };
    for f in files {
        open_path(app, f, Some(key));
    }
}

/// Saves the window's document.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn save(app: &Shared, key: u64) {
    let mut a = app.borrow_mut();
    let Some(w) = a.wins.iter().find(|w| w.key == key) else {
        return;
    };
    let Some(d) = doc_index(&a, w) else {
        return;
    };
    let msg = match a.session.save(d) {
        Ok(()) => {
            let path = a.session.docs[d].path.clone();
            format!("Saved{}", remember(&mut a, &path))
        }
        Err(e) => e,
    };
    a.wins
        .iter()
        .find(|w| w.key == key)
        .unwrap()
        .window
        .set_status(msg.into());
    drop(a);
    refresh_all(app);
}

/// Saves the window's document to another file, asking which.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn save_as(app: &Shared, key: u64) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("XTCE", &["xtce", "xml"])
        .save_file()
    else {
        return;
    };
    let mut a = app.borrow_mut();
    let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
        return;
    };
    let Some(d) = doc_index(&a, &a.wins[wi]) else {
        return;
    };
    let msg = match a.session.save_as(d, &path) {
        Ok(()) => {
            let path = a.session.docs[d].path.clone();
            a.wins[wi].path = Some(path.clone());
            format!("Saved{}", remember(&mut a, &path))
        }
        Err(e) => e,
    };
    a.wins[wi].window.set_status(msg.into());
    drop(a);
    refresh_all(app);
}

/// Closes the window's document, asking first if it has changes autosave
/// would not write.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn close_doc(app: &Shared, key: u64) {
    let (dirty, autosave) = {
        let a = app.borrow();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return;
        };
        let dirty = doc_index(&a, w).is_some_and(|d| a.session.docs[d].dirty());
        (dirty, a.autosave)
    };
    if dirty && !autosave {
        ask(
            app,
            "The document has changes that are not saved.  Its undo history \
             goes when it is closed.",
            &["Save and close", "Close without saving", "Cancel"],
            move |app, i| match i {
                0 => {
                    save(app, key);
                    really_close(app, key);
                }
                1 => really_close(app, key),
                _ => {}
            },
        );
    } else {
        if dirty {
            save(app, key);
        }
        really_close(app, key);
    }
}

/// Closes a window and its document, and the editor with its last window.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn really_close(app: &Shared, key: u64) {
    let mut a = app.borrow_mut();
    let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
        return;
    };
    if let Some(d) = doc_index(&a, &a.wins[wi]) {
        a.session.close(d);
    }
    let w = a.wins.remove(wi);
    let _ = w.window.hide();
    let last = a.wins.is_empty();
    drop(a);
    if last {
        let _ = slint::quit_event_loop();
    } else {
        refresh_all(app);
    }
}

/// Turns autosave on or off, and keeps the setting.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `_`   - The window's key; the setting is the editor's.
fn toggle_autosave(app: &Shared, _: u64) {
    let mut a = app.borrow_mut();
    a.autosave = !a.autosave;
    let on = a.autosave;
    let msg = match keep(&mut a, |s| s.autosave = on) {
        Ok(()) if on => {
            "Autosave is on: changes are written as they are made".into()
        }
        Ok(()) => {
            "Autosave is off: a recovery copy of unsaved changes is kept".into()
        }
        Err(e) => format!(
            "Autosave is {}, but the setting could not be kept: {e}",
            if on { "on" } else { "off" }
        ),
    };
    status_all(&a, &msg);
    drop(a);
    refresh_all(app);
}

/// Changes the settings kept, and takes the recent files they then list,
/// which may include what another editor running at the same time added.
///
/// # Arguments
///
/// * `a`      - The editor.
/// * `change` - Makes the change.
///
/// # Errors
///
/// Says why the settings could not be kept; the change is made in this
/// editor all the same.
fn keep(
    a: &mut App,
    change: impl FnOnce(&mut settings::Settings),
) -> Result<(), String> {
    let (kept, err) = match settings::update(a.settings_file.as_deref(), change)
    {
        Ok(s) => (s, None),
        Err(failed) => {
            let (s, e) = *failed;
            (s, Some(e))
        }
    };
    a.recent = kept.recent;
    err.map_or(Ok(()), Err)
}

/// Puts a file at the head of File > Open Recent, as opening or saving it
/// does.
///
/// # Arguments
///
/// * `a`    - The editor.
/// * `path` - The file.
///
/// # Returns
///
/// What to add to the status line: nothing, or why the list could not be
/// kept.
fn remember(a: &mut App, path: &std::path::Path) -> String {
    match keep(a, |s| s.remember(path)) {
        Ok(()) => String::new(),
        Err(e) => format!(" (the Open Recent list could not be kept: {e})"),
    }
}

/// Opens a file File > Open Recent offers, as File > Open opens one, or,
/// if it is no longer there, says so and takes it off the list.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key, whose status line says what happened.
/// * `path` - The file, as the list gives it.
fn open_recent(app: &Shared, key: u64, path: SharedString) {
    let path = PathBuf::from(path.as_str());
    if path.is_file() {
        open_path(app, path, Some(key));
        return;
    }
    let note = {
        let mut a = app.borrow_mut();
        match keep(&mut a, |s| {
            s.forget(&path);
        }) {
            Ok(()) => String::new(),
            Err(e) => format!(", but the list could not be kept: {e}"),
        }
    };
    refresh_all(app);
    status_of(
        app,
        key,
        &format!(
            "{} is no longer there, so it was taken off File > Open \
             Recent{note}",
            path.display()
        ),
    );
}

/// Empties File > Open Recent.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key, whose status line says what happened.
fn clear_recent(app: &Shared, key: u64) {
    let msg = match keep(&mut app.borrow_mut(), |s| s.recent.clear()) {
        Ok(()) => "File > Open Recent is empty".to_string(),
        Err(e) => format!(
            "File > Open Recent is empty here, but that could not be kept: \
             {e}"
        ),
    };
    refresh_all(app);
    status_of(app, key, &msg);
}

/// Closes every window, each as closing it does, asking first about a
/// document with changes autosave would not write; the editor ends with
/// the last.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `_`   - The window's key; every window is closed.
fn exit(app: &Shared, _: u64) {
    let keys: Vec<u64> = app.borrow().wins.iter().map(|w| w.key).collect();
    for k in keys {
        close_doc(app, k);
    }
}

/// Undoes or redoes in the window's document.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `back` - True to undo, false to redo.
fn history(app: &Shared, key: u64, back: bool) {
    let mut a = app.borrow_mut();
    let Some(w) = a.wins.iter().find(|w| w.key == key) else {
        return;
    };
    let Some(d) = doc_index(&a, w) else {
        return;
    };
    let r = if back {
        a.session.undo(d)
    } else {
        a.session.redo(d)
    };
    if let Err(e) = r {
        a.wins
            .iter()
            .find(|w| w.key == key)
            .unwrap()
            .window
            .set_status(e.into());
    }
    a.last_change = Instant::now();
    // A selection that the step took away goes with it.
    for wi in 0..a.wins.len() {
        let gone = match (doc_index(&a, &a.wins[wi]), a.wins[wi].selected) {
            (Some(d), Some(id)) => a.session.docs[d].doc.node(id).is_none(),
            _ => false,
        };
        if gone {
            a.wins[wi].selected = None;
        }
    }
    drop(a);
    refresh_all(app);
}

/// Selects a row by a click on its name: that row alone, or with Ctrl
/// held, added to or taken from those selected, or with Shift held, every
/// row from the selected one to it.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `index` - The row's place.
/// * `shift` - Whether Shift was held.
/// * `ctrl`  - Whether Ctrl was held.
fn pick(app: &Shared, key: u64, index: i32, shift: bool, ctrl: bool) {
    {
        let mut a = app.borrow_mut();
        let Some(w) = a.wins.iter_mut().find(|w| w.key == key) else {
            return;
        };
        let Some((k, _)) = w.keys.get(index as usize).cloned() else {
            return;
        };
        if shift {
            let from = w
                .keys
                .iter()
                .position(|(x, _)| Some(x.id()) == w.selected)
                .unwrap_or(index as usize);
            let (lo, hi) = (from.min(index as usize), from.max(index as usize));
            w.marked = w.keys[lo..=hi].iter().map(|(x, _)| x.clone()).collect();
        } else if ctrl {
            match w.marked.iter().position(|x| *x == k) {
                Some(i) => {
                    w.marked.remove(i);
                }
                None => w.marked.push(k.clone()),
            }
        } else {
            w.marked = vec![k.clone()];
        }
        w.selected = Some(k.id());
        w.usages.clear();
    }
    refresh_all(app);
}

/// Selects the rows a drag went across.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `from` - The place of the row the drag started on.
/// * `to`   - The place of the row it ended on.
/// * `add`  - Whether they are added to those selected, Ctrl being held.
fn mark_range(app: &Shared, key: u64, from: i32, to: i32, add: bool) {
    {
        let mut a = app.borrow_mut();
        let Some(w) = a.wins.iter_mut().find(|w| w.key == key) else {
            return;
        };
        let n = w.keys.len();
        if n == 0 {
            return;
        }
        let lo = (from.min(to).max(0) as usize).min(n - 1);
        let hi = (from.max(to).max(0) as usize).min(n - 1);
        if !add {
            w.marked.clear();
        }
        for (k, _) in &w.keys[lo..=hi] {
            if !w.marked.contains(k) {
                w.marked.push(k.clone());
            }
        }
        w.selected = Some(w.keys[to.clamp(0, n as i32 - 1) as usize].0.id());
        w.usages.clear();
    }
    refresh_all(app);
}

/// Opens or closes the selected elements, and everything in them, to a
/// depth.  Opening opens each one less deep than it, so that the rows down
/// to it are shown, and leaves open what is open; closing closes each one
/// as deep or deeper, so that none deeper is shown, and leaves closed what
/// is closed.  Elements outside the selection are left as they are.
///
/// # Arguments
///
/// * `app`     - The editor.
/// * `key`     - The window's key.
/// * `depth`   - The depth.
/// * `opening` - Whether to open, rather than close.
fn depth_to(app: &Shared, key: u64, depth: i32, opening: bool) {
    reshape(app, key, |doc, w| {
        /// Opens or closes an element and those in it.
        ///
        /// # Arguments
        ///
        /// * `e`       - The element.
        /// * `at`      - How deep it is.
        /// * `depth`   - The depth opened or closed to.
        /// * `opening` - Whether to open.
        /// * `open`    - The open elements, changed.
        fn walk(
            e: &Element,
            at: i32,
            depth: i32,
            opening: bool,
            open: &mut HashSet<Id>,
        ) {
            if opening && at < depth {
                open.insert(e.id);
            } else if !opening && at >= depth {
                open.remove(&e.id);
            }
            // Opening goes no deeper than the depth; closing goes all the
            // way, since a closed element may hide open ones.
            if !opening || at + 1 < depth {
                for k in e.elements() {
                    walk(k, at + 1, depth, opening, open);
                }
            }
        }
        let tops: Vec<(Id, i32)> = w
            .keys
            .iter()
            .filter(|(k, _)| w.marked.contains(k))
            .filter_map(|(k, at)| match k {
                RowKey::Node(id) if doc.element(*id).is_some() => {
                    Some((*id, *at))
                }
                _ => None,
            })
            .collect();
        for (id, at) in tops {
            if let Some(e) = doc.element(id) {
                walk(e, at, depth, opening, &mut w.open);
            }
        }
    });
}

/// Changes which rows of a window's outline are open or selected, from
/// its document, and draws the windows again.
///
/// # Arguments
///
/// * `app`    - The editor.
/// * `key`    - The window's key.
/// * `change` - Makes the change, given the document and the window;
///              not called for a window with no document.
fn reshape(app: &Shared, key: u64, change: impl FnOnce(&Document, &mut Win)) {
    {
        let mut a = app.borrow_mut();
        let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
            return;
        };
        let Some(d) = doc_index(&a, &a.wins[wi]) else {
            return;
        };
        let a = &mut *a;
        change(&a.session.docs[d].doc, &mut a.wins[wi]);
    }
    refresh_all(app);
}

/// Opens or closes a row.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `id`  - The row's id.
fn toggle(app: &Shared, key: u64, id: i32) {
    {
        let mut a = app.borrow_mut();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            let id = id as Id;
            if !w.open.remove(&id) {
                w.open.insert(id);
            }
        }
    }
    refresh_all(app);
}

/// Sets an attribute of an element.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `id`    - The element.
/// * `name`  - The attribute.
/// * `value` - Its value.
fn set_attr(
    app: &Shared,
    key: u64,
    id: i32,
    name: SharedString,
    value: SharedString,
) {
    let id = id as Id;
    change(app, key, &format!("set {name}"), |s, d| {
        Ok(edit::set_attr(&s.docs[d].doc, id, &name, &value)
            .map(|op| {
                vec![Change {
                    doc: d,
                    ops: vec![op],
                }]
            })
            .unwrap_or_default())
    });
    // An attribute being added is no longer once it is given.
    let mut a = app.borrow_mut();
    let given = selection_doc(&a, key).is_some_and(|d| {
        a.session.docs[d]
            .doc
            .element(id)
            .is_some_and(|e| e.get(&name).is_some())
    });
    if given {
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            w.adding.retain(|(i, n)| !(*i == id && n == name.as_str()));
        }
        drop(a);
        refresh_all(app);
    }
}

/// Takes an attribute of an element out, or, if it is only being added,
/// stops adding it.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `id`   - The element.
/// * `name` - The attribute.
fn remove_attr(app: &Shared, key: u64, id: i32, name: SharedString) {
    let id = id as Id;
    {
        let mut a = app.borrow_mut();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            let n = w.adding.len();
            w.adding.retain(|(i, x)| !(*i == id && x == name.as_str()));
            if w.adding.len() != n {
                drop(a);
                refresh_all(app);
                return;
            }
        }
    }
    change(app, key, &format!("remove {name}"), |s, d| {
        Ok(edit::remove_attr(&s.docs[d].doc, id, &name)
            .map(|op| {
                vec![Change {
                    doc: d,
                    ops: vec![op],
                }]
            })
            .unwrap_or_default())
    });
}

/// Shows an empty field for an attribute to be added to an element.  The
/// attribute is put in the document only when it is given a value, since
/// an empty one is seldom allowed.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `id`   - The element.
/// * `name` - The attribute.
fn add_attr(app: &Shared, key: u64, id: i32, name: SharedString) {
    {
        let mut a = app.borrow_mut();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            let id = id as Id;
            w.adding.push((id, name.to_string()));
            w.open.insert(id);
            w.window.set_status(
                format!("Give {name} a value and press Enter").into(),
            );
        }
    }
    refresh_all(app);
}

/// Sets an element's value.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `id`   - The element.
/// * `text` - The value.
fn set_value(app: &Shared, key: u64, id: i32, text: SharedString) {
    let id = id as Id;
    change(app, key, "set the value", |s, d| {
        Ok(edit::set_text(&s.docs[d].doc, id, &text)
            .map(|op| {
                vec![Change {
                    doc: d,
                    ops: vec![op],
                }]
            })
            .unwrap_or_default())
    });
}

/// Sets a comment's text.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `id`   - The comment.
/// * `text` - The text.
fn set_comment(app: &Shared, key: u64, id: i32, text: SharedString) {
    let id = id as Id;
    change(app, key, "edit the comment", |s, d| {
        let op = edit::set_comment(&s.docs[d].doc, id, &text)?;
        Ok(vec![Change {
            doc: d,
            ops: vec![op],
        }])
    });
}

/// The index of a window's document.
///
/// # Arguments
///
/// * `a`   - The editor.
/// * `key` - The window's key.
///
/// # Returns
///
/// The index, if the window has a document.
fn selection_doc(a: &App, key: u64) -> Option<usize> {
    doc_index(a, a.wins.iter().find(|w| w.key == key)?)
}

/// Puts a new comment before the selected element.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn add_comment(app: &Shared, key: u64) {
    let Some((_, id)) = selection(&app.borrow(), key) else {
        return;
    };
    let mut new_id = 0;
    change(app, key, "add a comment", |s, d| {
        let doc = &s.docs[d].doc;
        let (parent, _) =
            doc.parent_of(id).ok_or("the root has no place before it")?;
        let p = doc.element(parent).ok_or("comments go inside the root")?;
        let at = p.elements().position(|c| c.id == id).ok_or("not found")?;
        new_id = doc.last_id + 1;
        let c = Node::Comment(Comment {
            id: new_id,
            text: " ".to_string(),
        });
        let op = edit::insert(doc, parent, at, vec![c]).ok_or("not found")?;
        Ok(vec![Change {
            doc: d,
            ops: vec![op],
        }])
    });
    // The new comment's id is past the document's last, which is moved on
    // so the id is never given again.
    let mut a = app.borrow_mut();
    if let Some((d, _)) = selection(&a, key) {
        let doc = &mut a.session.docs[d].doc;
        if doc.node(new_id).is_some() {
            doc.last_id = doc.last_id.max(new_id);
            if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
                w.selected = Some(new_id);
                w.marked = vec![RowKey::Node(new_id)];
            }
        }
    }
    drop(a);
    refresh_all(app);
}

/// Puts a new element, complete, in the selected element, at the first
/// place from the end its version allows it.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `decl` - The new element's declaration.
fn insert_decl(app: &Shared, key: u64, decl: i32) {
    let Some((_, parent)) = selection(&app.borrow(), key) else {
        return;
    };
    let mut made: Option<Id> = None;
    let mut last = 0;
    change(app, key, "insert", |s, d| {
        let o = &s.docs[d];
        let version = o.report.version.ok_or("no version")?;
        let p = o.doc.element(parent).ok_or("nothing selected")?;
        let n = p.elements().count();
        let at = (0..=n)
            .rev()
            .find(|&at| {
                insertable(&o.doc, &o.report, parent, at)
                    .contains(&(decl as usize))
            })
            .ok_or("that may not be put in here")?;
        let prefix = p.prefix().unwrap_or("").to_string();
        let mut m = Maker::new(version.schema(), &prefix, o.doc.last_id);
        let e = m
            .element(decl as usize)
            .ok_or("it cannot be made complete")?;
        made = Some(e.id);
        last = m.last_id;
        let op = edit::insert(&o.doc, parent, at, vec![Node::Element(e)])
            .ok_or("not found")?;
        Ok(vec![Change {
            doc: d,
            ops: vec![op],
        }])
    });
    finish_insert(app, key, parent, made, last);
}

/// Selects what was just put in, in place of what was selected, and moves
/// the document's last id past the ids it was made with.
///
/// # Arguments
///
/// * `app`    - The editor.
/// * `key`    - The window's key.
/// * `parent` - Where it was put in.
/// * `made`   - The new element's id, if one was made.
/// * `last`   - The last id it was made with.
fn finish_insert(
    app: &Shared,
    key: u64,
    parent: Id,
    made: Option<Id>,
    last: Id,
) {
    let mut a = app.borrow_mut();
    let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
        return;
    };
    let Some(d) = doc_index(&a, &a.wins[wi]) else {
        return;
    };
    if let Some(id) = made {
        let doc = &mut a.session.docs[d].doc;
        if doc.node(id).is_some() {
            doc.last_id = doc.last_id.max(last);
            let w = &mut a.wins[wi];
            w.open.insert(parent);
            w.selected = Some(id);
            w.marked = vec![RowKey::Node(id)];
        }
    }
    drop(a);
    refresh_all(app);
}

/// Puts a ready-made part in the selected element.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `index` - The part's index in [`tools::TEMPLATES`].
fn insert_template(app: &Shared, key: u64, index: i32) {
    let Some((_, parent)) = selection(&app.borrow(), key) else {
        return;
    };
    let Some(t) = tools::TEMPLATES.get(index as usize) else {
        return;
    };
    let mut made = None;
    let mut last = 0;
    change(app, key, &format!("insert {}", t.title), |s, d| {
        let o = &s.docs[d];
        let version = o.report.version.ok_or("no version")?;
        let p = o.doc.element(parent).ok_or("nothing selected")?;
        let prefix = p.prefix().unwrap_or("").to_string();
        let (e, l) = t.element(version, &prefix, o.doc.last_id)?;
        let schema = version.schema();
        let n = p.elements().count();
        let at = (0..=n)
            .rev()
            .find(|&at| {
                insertable(&o.doc, &o.report, parent, at)
                    .iter()
                    .any(|dc| schema.elements[*dc].name == e.local())
            })
            .ok_or("that may not be put in here")?;
        made = Some(e.id);
        last = l;
        let op = edit::insert(&o.doc, parent, at, vec![Node::Element(e)])
            .ok_or("not found")?;
        Ok(vec![Change {
            doc: d,
            ops: vec![op],
        }])
    });
    finish_insert(app, key, parent, made, last);
}

/// The rows the Edit menu's acts act on: those selected together, or the
/// selected row alone, less any inside another of them.
///
/// # Arguments
///
/// * `a`   - The editor.
/// * `key` - The window's key.
///
/// # Returns
///
/// The document's index and the rows, in document order; `None` without
/// a document.
fn acted(a: &App, key: u64) -> Option<(usize, Vec<Id>)> {
    let w = a.wins.iter().find(|w| w.key == key)?;
    let d = doc_index(a, w)?;
    let mut ids: Vec<Id> = w
        .marked
        .iter()
        .filter_map(|k| match k {
            RowKey::Node(id) => Some(*id),
            _ => None,
        })
        .collect();
    if ids.is_empty() {
        ids.extend(w.selected);
    }
    Some((d, transfer::roots(&a.session.docs[d].doc, &ids)))
}

/// Takes the rows selected out, as one step, asking first if a definition
/// among them is named by a reference outside them.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn delete_selected(app: &Shared, key: u64) {
    let (msg, roots, usages) = {
        let a = app.borrow();
        let Some((d, roots)) = acted(&a, key) else {
            return;
        };
        if roots.is_empty() {
            return;
        }
        let usages = transfer::outside_usages(&a.session, d, &roots);
        let mut msg = format!(
            "{} {} still named by {} reference(s):\n",
            transfer::describe(&a.session.docs[d].doc, &roots),
            if roots.len() == 1 { "is" } else { "are" },
            usages.len()
        );
        for (name, l) in usages.iter().take(10) {
            let o = &a.session.docs[l.doc];
            msg.push_str(&format!(
                "\n{name}: {} line {}",
                o.path
                    .file_name()
                    .map_or("?".into(), |n| n.to_string_lossy()),
                o.doc.line_of(l.id).unwrap_or(1)
            ));
        }
        if usages.len() > 10 {
            msg.push_str(&format!("\nand {} more", usages.len() - 10));
        }
        msg.push_str(
            "\n\nDelete anyway?  The references will then name nothing.",
        );
        (msg, roots, usages)
    };
    if usages.is_empty() {
        remove_rows(app, key, &roots, "delete");
        return;
    }
    ask(
        app,
        &msg,
        &["Delete anyway", "Show the usages", "Cancel"],
        move |app, i| match i {
            0 => {
                remove_rows(app, key, &roots, "delete");
            }
            1 => {
                show_usages(app, key, usages.iter().map(|(_, l)| *l).collect())
            }
            _ => {}
        },
    );
}

/// Takes rows out, as one step, and moves the selection to the row
/// before the first of them that is still there.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `roots` - The rows, as [`transfer::roots`] gives them.
/// * `verb`  - What the step is, "delete" or "cut", for the Undo menu
///             item.
///
/// # Returns
///
/// Whether they were taken out.
fn remove_rows(app: &Shared, key: u64, roots: &[Id], verb: &str) -> bool {
    let Some(first) = roots.first().copied() else {
        return false;
    };
    // The elements and comments shown before them, nearest first, which
    // the selection may move to: found now, while they are still shown.
    let (before, label) = {
        let a = app.borrow();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return false;
        };
        let Some(d) = doc_index(&a, w) else {
            return false;
        };
        let i = w.keys.iter().position(|(k, _)| *k == RowKey::Node(first));
        let before: Vec<Id> = w.keys[..i.unwrap_or(0)]
            .iter()
            .rev()
            .filter_map(|(k, _)| match k {
                RowKey::Node(x) => Some(*x),
                _ => None,
            })
            .collect();
        let what = transfer::describe(&a.session.docs[d].doc, roots);
        (before, format!("{verb} {what}"))
    };
    let done = change(app, key, &label, |s, d| {
        transfer::delete_changes(s, d, roots)
    });
    let mut a = app.borrow_mut();
    let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
        return done;
    };
    let Some(d) = doc_index(&a, &a.wins[wi]) else {
        return done;
    };
    if done {
        // The selection, and its mark, move to the nearest element or
        // comment before them that is still there, their own comments
        // having gone with them.
        let doc = &a.session.docs[d].doc;
        let to = before.into_iter().find(|x| doc.node(*x).is_some());
        let w = &mut a.wins[wi];
        w.selected = to;
        w.marked = to.map(RowKey::Node).into_iter().collect();
    }
    drop(a);
    refresh_all(app);
    done
}

/// Lists references in place of the problems, as Find usages does.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `locs` - Where the references are.
fn show_usages(app: &Shared, key: u64, locs: Vec<Loc>) {
    let n = locs.len();
    {
        let mut a = app.borrow_mut();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            w.usages = locs;
            w.window.set_status(
                format!(
                    "{n} usage(s); select a row in the outline to see the \
                     problems again"
                )
                .into(),
            );
        }
    }
    refresh_all(app);
    let a = app.borrow();
    if let Some(w) = a.wins.iter().find(|w| w.key == key) {
        w.window.set_problems_title(format!("Usages: {n}").into());
    }
}

/// Moves the rows selected, a run of sibling elements, up past the
/// element before them or down past the one after them, as one step.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `up`  - True to move them up.
fn move_selected(app: &Shared, key: u64, up: bool) {
    let Some((_, roots)) = acted(&app.borrow(), key) else {
        return;
    };
    change(
        app,
        key,
        if up { "move up" } else { "move down" },
        |s, d| transfer::shift_changes(s, d, &roots, up),
    );
}

/// Puts the rows selected on the clipboard as XTCE text.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
///
/// # Returns
///
/// The text and what it is, or `None` if nothing is selected.
fn copy_rows(app: &Shared, key: u64) -> Option<(String, String)> {
    let mut a = app.borrow_mut();
    let (d, roots) = acted(&a, key)?;
    if roots.is_empty() {
        return None;
    }
    let doc = &a.session.docs[d].doc;
    let text = transfer::copy_text(doc, &roots);
    let what = transfer::describe(doc, &roots);
    let notes = transfer::copy_notes(&a.session, d, &roots);
    a.copied = Some((text.clone(), notes));
    let msg = match a.clip.set(&text) {
        Ok(()) => format!("Copied {what}"),
        Err(e) => format!(
            "Copied {what} for this editor only: the desktop's clipboard \
             could not be used: {e}"
        ),
    };
    if let Some(w) = a.wins.iter().find(|w| w.key == key) {
        w.window.set_status(msg.into());
    }
    Some((text, what))
}

/// Copies the rows selected to the clipboard.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn copy(app: &Shared, key: u64) {
    copy_rows(app, key);
    refresh_all(app);
}

/// Copies the rows selected to the clipboard and takes them out, as one
/// step; pasting them then moves them.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn cut(app: &Shared, key: u64) {
    let Some((d, roots)) = acted(&app.borrow(), key) else {
        return;
    };
    let usages = transfer::outside_usages(&app.borrow().session, d, &roots);
    let Some((text, what)) = copy_rows(app, key) else {
        return;
    };
    if !remove_rows(app, key, &roots, "cut") {
        return;
    }
    let mut a = app.borrow_mut();
    let o = &a.session.docs[d];
    let group = o.undo.last().map_or(0, |e| e.group);
    let path = o.path.clone();
    a.cut = Some(Cut {
        path,
        group,
        text,
        roots,
    });
    if !usages.is_empty() {
        if let Some(w) = a.wins.iter().find(|w| w.key == key) {
            w.window.set_status(
                format!(
                    "cut {what}: done; {} reference(s) name nothing until \
                     it is pasted",
                    usages.len()
                )
                .into(),
            );
        }
    }
}

/// Pastes the clipboard after the selection, or if that is not allowed,
/// in it, as Ctrl+V does.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn paste_here(app: &Shared, key: u64) {
    let into = {
        let a = app.borrow();
        a.wins.iter().find(|w| w.key == key).is_some_and(|w| {
            !w.window.get_paste_after() && w.window.get_paste_into()
        })
    };
    paste(app, key, if into { 2 } else { 1 });
}

/// Pastes the clipboard beside the selection or in it: a move of rows cut
/// and not yet put back, or else a copy.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `place` - 0 before the selection, 1 after it, 2 in it.
fn paste(app: &Shared, key: u64, place: i32) {
    let Some(place) = Place::of(place) else {
        return;
    };
    let text = app.borrow_mut().clip.get();
    if move_cut(app, key, place, &text) {
        return;
    }
    let made = {
        let a = app.borrow();
        let Some((d, sel)) = selection(&a, key) else {
            return;
        };
        let o = &a.session.docs[d];
        let r = (|| {
            let version =
                o.report.version.ok_or("the document has no version")?;
            let (parent, at) = transfer::place_of(&o.doc, sel, place)
                .ok_or("nothing may be put there")?;
            let nodes =
                transfer::fragment(&text, &o.doc, parent, version.namespace())?;
            let label = format!(
                "paste {} {} {}",
                transfer::describe_nodes(&nodes),
                place.word(),
                transfer::describe_one(&o.doc, sel)
            );
            Ok::<_, String>((parent, at, nodes, label))
        })();
        match r {
            Ok(x) => x,
            Err(e) => {
                drop(a);
                status_of(app, key, &e);
                return;
            }
        }
    };
    let (parent, at, nodes, label) = made;
    let notes = match &app.borrow().copied {
        Some((t, notes)) if *t == text => notes.clone(),
        _ => Vec::new(),
    };
    put_copy(app, key, parent, at, nodes, &notes, &label);
}

/// Puts copies of rows in a window's document, as one step, keeping the
/// references in them naming what they named, and selects them.
///
/// # Arguments
///
/// * `app`    - The editor.
/// * `key`    - The window's key.
/// * `parent` - The element they go in.
/// * `at`     - Where among its elements.
/// * `nodes`  - What to put in, as [`transfer::fragment`] gives it.
/// * `notes`  - What the references in it named where it was copied.
/// * `label`  - What the step is, for the Undo menu item.
fn put_copy(
    app: &Shared,
    key: u64,
    parent: Id,
    at: usize,
    nodes: Vec<Node>,
    notes: &[RefNote],
    label: &str,
) {
    let mut ids = Vec::new();
    let mut last = 0;
    let mut counts = (0, 0);
    let done = change(app, key, label, |s, d| {
        let p = transfer::paste_changes(s, d, parent, at, nodes, notes)?;
        ids = p.ids;
        last = p.last;
        counts = (p.rewritten, p.unkept);
        Ok(p.changes)
    });
    if !done {
        return;
    }
    let dupes = {
        let mut a = app.borrow_mut();
        let Some(d) = selection_doc(&a, key) else {
            return;
        };
        let doc = &mut a.session.docs[d].doc;
        doc.last_id = doc.last_id.max(last);
        duplicates(&a.session, d, &ids)
    };
    show_put(app, key, parent, &ids);
    let mut msg = moved_message(label, counts.0, counts.1);
    if dupes > 0 {
        msg.push_str(&format!(
            "; {dupes} of what was put in has the name of a definition \
             already there, marked W: rename it (Edit > Rename everywhere)"
        ));
    }
    status_of(app, key, &msg);
}

/// How many of some new elements are definitions with the name of another
/// already there, which the problems mark as a warning.
///
/// # Arguments
///
/// * `s`   - The session.
/// * `d`   - The document's index.
/// * `ids` - The elements, and everything in them.
///
/// # Returns
///
/// How many.
fn duplicates(s: &Session, d: usize, ids: &[Id]) -> usize {
    let doc = &s.docs[d].doc;
    let inside = |id: Id| doc.ancestry(id).iter().any(|a| ids.contains(a));
    let defs = &s.index.defs;
    defs.iter()
        .filter(|x| x.loc.doc == d && inside(x.loc.id))
        .filter(|x| {
            defs.iter()
                .any(|y| y.loc != x.loc && y.kind == x.kind && y.key == x.key)
        })
        .count()
}

/// Selects rows just put in, opening every row above them.
///
/// # Arguments
///
/// * `app`    - The editor.
/// * `key`    - The window's key.
/// * `parent` - Where they were put.
/// * `ids`    - The rows' elements and comments.
fn show_put(app: &Shared, key: u64, parent: Id, ids: &[Id]) {
    {
        let mut a = app.borrow_mut();
        let Some(wi) = a.wins.iter().position(|w| w.key == key) else {
            return;
        };
        let Some(d) = doc_index(&a, &a.wins[wi]) else {
            return;
        };
        let chain = a.session.docs[d].doc.ancestry(parent);
        let w = &mut a.wins[wi];
        w.open.extend(chain);
        w.selected = ids.first().copied();
        w.marked = ids.iter().map(|id| RowKey::Node(*id)).collect();
        w.usages.clear();
    }
    refresh_all(app);
}

/// Puts back rows that were cut, if the clipboard still holds them and
/// the cut is still the last change to their document, as a move: the cut
/// is undone and the move made in its place, as one step, with the
/// references to what moved written again.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `place` - Where, beside the selection or in it.
/// * `text`  - What the clipboard holds.
///
/// # Returns
///
/// True if it was such a paste, made or refused.
fn move_cut(app: &Shared, key: u64, place: Place, text: &str) -> bool {
    let mut a = app.borrow_mut();
    let Some(cut) = a.cut.clone() else {
        return false;
    };
    let from = a.session.docs.iter().position(|o| o.path == cut.path);
    let still = from.is_some_and(|f| {
        a.session.docs[f].undo.last().map(|e| e.group) == Some(cut.group)
    });
    if cut.text != text || !still {
        a.cut = None;
        return false;
    }
    let from = from.expect("checked above");
    let Some((to, sel)) = selection(&a, key) else {
        return false;
    };
    let Some((parent, at)) =
        transfer::place_of(&a.session.docs[to].doc, sel, place)
    else {
        return false;
    };
    // The place is named by the element it is before, which putting the
    // rows back does not move.
    let anchor = a.session.docs[to]
        .doc
        .element(parent)
        .and_then(|p| p.elements().nth(at).map(|e| e.id));
    if a.session.undo(from).is_err() {
        a.cut = None;
        return false;
    }
    let s = &a.session;
    let at = match anchor {
        Some(x) => s.docs[to]
            .doc
            .element(parent)
            .and_then(|p| p.elements().position(|e| e.id == x))
            .unwrap_or(at),
        None => s.docs[to]
            .doc
            .element(parent)
            .map_or(at, |p| p.elements().count()),
    };
    let label = format!(
        "move {} {} {}",
        transfer::describe(&s.docs[from].doc, &cut.roots),
        place.word(),
        transfer::describe_one(&s.docs[to].doc, sel)
    );
    let r = transfer::move_changes(s, from, &cut.roots, to, parent, at)
        .and_then(|m| {
            let extra = (m.ids.clone(), m.last, m.rewritten, m.unkept);
            a.session.apply(m.changes, &label).map(|()| extra)
        });
    let msg = match r {
        Ok((ids, last, rewritten, unkept)) => {
            a.last_change = Instant::now();
            a.cut = None;
            let doc = &mut a.session.docs[to].doc;
            doc.last_id = doc.last_id.max(last);
            drop(a);
            show_put(app, key, parent, &ids);
            moved_message(&label, rewritten, unkept)
        }
        Err(e) => {
            // The rows stay cut.
            let _ = a.session.redo(from);
            drop(a);
            refresh_all(app);
            e
        }
    };
    status_of(app, key, &msg);
    true
}

/// What the status line says of a move.
///
/// # Arguments
///
/// * `label`     - The move, as the Undo menu item names it.
/// * `rewritten` - How many references were written again.
/// * `unkept`    - How many could not be.
///
/// # Returns
///
/// The message.
fn moved_message(label: &str, rewritten: usize, unkept: usize) -> String {
    let mut msg = format!("{label}: done");
    if rewritten > 0 {
        msg.push_str(&format!(
            "; {rewritten} reference(s) written again to name what they \
             named"
        ));
    }
    if unkept > 0 {
        msg.push_str(&format!(
            "; {unkept} reference(s) no longer name what they named, and \
             no reference from where they are can"
        ));
    }
    msg
}

/// Where a drop on a row would put the rows selected.
///
/// # Arguments
///
/// * `a`     - The editor.
/// * `key`   - The window's key.
/// * `index` - The row's place in the outline.
/// * `place` - 0 before it, 1 after it, 2 in it.
/// * `copy`  - True if copies of them would go there, Ctrl being held,
///             rather than they themselves.
/// * `from`  - The place of the row whose grip is dragged: the rows
///             selected if it is one of them, or else that row alone.
///
/// # Returns
///
/// The document's index, the rows, the parent and the place among its
/// elements they would go, and the Undo menu's name for the move or
/// copy.
///
/// # Errors
///
/// Says why they may not go there.
fn drop_target(
    a: &App,
    key: u64,
    index: i32,
    place: i32,
    copy: bool,
    from: i32,
) -> Result<(usize, Vec<Id>, Id, usize, String), String> {
    let w = a.wins.iter().find(|w| w.key == key).ok_or("no window")?;
    let (d, mut roots) = acted(a, key).ok_or("no document")?;
    if let Some((k @ RowKey::Node(id), _)) = w.keys.get(from as usize) {
        if !w.marked.contains(k) {
            roots = transfer::roots(&a.session.docs[d].doc, &[*id]);
        }
    }
    if roots.is_empty() {
        return Err("nothing is selected".into());
    }
    let (k, _) = w.keys.get(index as usize).ok_or("no such row")?;
    // On an attribute's row, the rows go in its element.
    let (id, place) = match k {
        RowKey::Node(id) => (*id, Place::of(place).ok_or("no such place")?),
        other => (other.id(), Place::Into),
    };
    let o = &a.session.docs[d];
    // A copy may go beside what it copies, or in it.
    if !copy && roots.contains(&id) {
        return Err("that is where they are".into());
    }
    let (parent, at) = transfer::place_of(&o.doc, id, place)
        .ok_or("nothing may be put there")?;
    if !copy && o.doc.ancestry(parent).iter().any(|x| roots.contains(x)) {
        return Err("rows cannot be moved into themselves".into());
    }
    let first = roots
        .iter()
        .find_map(|r| o.doc.element(*r).map(|e| e.local().to_string()));
    transfer::fits(&o.doc, &o.report, parent, at, first.as_deref())?;
    let label = format!(
        "{} {} {} {}",
        if copy { "copy" } else { "move" },
        transfer::describe(&o.doc, &roots),
        place.word(),
        transfer::describe_one(&o.doc, id)
    );
    Ok((d, roots, parent, at, label))
}

/// Says what letting go of rows dragged over a row would do.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `index` - The row's place in the outline.
/// * `place` - 0 before it, 1 after it, 2 in it.
/// * `copy`  - True if copies of them would go, Ctrl being held.
/// * `from`  - The place of the row whose grip is dragged.
///
/// # Returns
///
/// Whether they may go there, and the words to show.
fn drop_what(
    app: &Shared,
    key: u64,
    index: i32,
    place: i32,
    copy: bool,
    from: i32,
) -> DropInfo {
    match drop_target(&app.borrow(), key, index, place, copy, from) {
        Ok((.., label)) => DropInfo {
            ok: true,
            words: label.into(),
        },
        Err(e) => DropInfo {
            ok: false,
            words: format!("\u{2717} not here: {e}").into(),
        },
    }
}

/// Moves the rows selected to where they were dropped, or with Ctrl
/// held puts copies of them there, as one step, with the references to
/// what moved, or in the copies, written again.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `index` - The place of the row they were dropped on.
/// * `place` - 0 before it, 1 after it, 2 in it.
/// * `copy`  - True to put copies there, Ctrl being held.
/// * `from`  - The place of the row whose grip was dragged: the rows
///             selected if it is one of them, or else that row alone.
fn drop_rows(
    app: &Shared,
    key: u64,
    index: i32,
    place: i32,
    copy: bool,
    from: i32,
) {
    let found = drop_target(&app.borrow(), key, index, place, copy, from);
    let (d, roots, parent, at, label) = match found {
        Ok(x) => x,
        Err(e) => {
            status_of(app, key, &e);
            return;
        }
    };
    if copy {
        let made = {
            let a = app.borrow();
            let o = &a.session.docs[d];
            let ns = o.report.version.map(|v| v.namespace()).unwrap_or("");
            let text = transfer::copy_text(&o.doc, &roots);
            transfer::fragment(&text, &o.doc, parent, ns)
                .map(|n| (n, transfer::copy_notes(&a.session, d, &roots)))
        };
        match made {
            Ok((nodes, notes)) => {
                put_copy(app, key, parent, at, nodes, &notes, &label)
            }
            Err(e) => status_of(app, key, &e),
        }
        return;
    }
    let mut counts = (0, 0);
    let done = change(app, key, &label, |s, _| {
        let m = transfer::move_changes(s, d, &roots, d, parent, at)?;
        counts = (m.rewritten, m.unkept);
        Ok(m.changes)
    });
    if done {
        show_put(app, key, parent, &roots);
        status_of(app, key, &moved_message(&label, counts.0, counts.1));
    }
}

/// Renames the selected definition and every reference to it, asking for
/// the new name.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn rename(app: &Shared, key: u64) {
    let Some((d, id)) = selection(&app.borrow(), key) else {
        return;
    };
    let old = app.borrow().session.docs[d]
        .doc
        .element(id)
        .and_then(|e| e.get("name"));
    let old = old.unwrap_or_default();
    let start = old.clone();
    input(
        app,
        &format!(
            "Rename {old}, and every reference to it in the open \
             documents, to:"
        ),
        &start,
        move |app, new| {
            change(app, key, &format!("rename {old} to {new}"), |s, _| {
                s.rename_changes(Loc { doc: d, id }, &new)
            });
        },
    );
}

/// Lists where the selected definition is used, in place of the problems.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn find_usages(app: &Shared, key: u64) {
    let locs = {
        let a = app.borrow();
        let Some((d, id)) = selection(&a, key) else {
            return;
        };
        let Some(def) = a.session.index.def_at(Loc { doc: d, id }) else {
            return;
        };
        a.session.index.usages(def).iter().map(|r| r.loc).collect()
    };
    show_usages(app, key, locs);
}

/// Goes to what an attribute of an element refers to, opening a window
/// for its document if it is in another.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `id`   - The element.
/// * `name` - The attribute.
fn follow(app: &Shared, key: u64, id: i32, name: SharedString) {
    let target = {
        let a = app.borrow();
        let Some(d) = selection_doc(&a, key) else {
            return;
        };
        let id = id as Id;
        a.session
            .index
            .refs
            .iter()
            .find(|r| {
                r.loc == Loc { doc: d, id }
                    && r.attr.as_deref() == Some(name.as_str())
            })
            .and_then(|r| r.target)
            .map(|t| a.session.index.defs[t].loc)
    };
    match target {
        Some(loc) => reveal(app, loc),
        None => {
            let a = app.borrow();
            if let Some(w) = a.wins.iter().find(|w| w.key == key) {
                w.window.set_status(
                    format!("{name} names nothing in the open documents")
                        .into(),
                );
            }
        }
    }
}

/// Shows an element in the window of its document, opening one if there
/// is none, with every row above it open.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `loc` - The element.
fn reveal(app: &Shared, loc: Loc) {
    let path = app.borrow().session.docs[loc.doc].path.clone();
    let key = app
        .borrow()
        .wins
        .iter()
        .find(|w| w.path.as_ref() == Some(&path))
        .map(|w| w.key);
    let key = key.unwrap_or_else(|| new_window(app, Some(path)));
    {
        let mut a = app.borrow_mut();
        let chain = a.session.docs[loc.doc].doc.ancestry(loc.id);
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            for at in chain {
                if at != loc.id {
                    w.open.insert(at);
                }
            }
            w.selected = Some(loc.id);
            w.marked = vec![RowKey::Node(loc.id)];
            w.usages.clear();
            w.reveals += 1;
            let _ = w.window.show();
        }
    }
    refresh_all(app);
}

/// Selects the element a problem or usage row is about.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `id`  - The row's element.
fn pick_problem(app: &Shared, key: u64, id: i32) {
    let loc = {
        let a = app.borrow();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return;
        };
        match w.usages.iter().find(|l| l.id == id as Id) {
            Some(l) => *l,
            None => match doc_index(&a, w) {
                Some(d) => Loc {
                    doc: d,
                    id: id as Id,
                },
                None => return,
            },
        }
    };
    let keep = !app
        .borrow()
        .wins
        .iter()
        .find(|w| w.key == key)
        .is_some_and(|w| w.usages.is_empty());
    let usages = if keep {
        app.borrow()
            .wins
            .iter()
            .find(|w| w.key == key)
            .map(|w| w.usages.clone())
    } else {
        None
    };
    reveal(app, loc);
    // Following a usage keeps the list of usages showing.
    if let Some(u) = usages {
        let mut a = app.borrow_mut();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
            w.usages = u;
        }
        drop(a);
        refresh_all(app);
    }
}

/// Starts converting the window's document to another version, once
/// that version's schema is read, asking first if it has to be
/// downloaded.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `v`   - The version, as its name.
fn start_convert(app: &Shared, key: u64, v: SharedString) {
    let Some(target) = Version::parse(&v) else {
        return;
    };
    with_schemas(app, vec![target], move |app| convert_to(app, key, v));
}

/// Opens the dialog for converting a window's document to another
/// version, whose schema has been read.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `v`   - The version, as the menu names it.
fn convert_to(app: &Shared, key: u64, v: SharedString) {
    let Some(target) = Version::parse(&v) else {
        return;
    };
    let dialog = ConvertDialog::new().expect("the dialog can be made");
    dialog.set_target(v.clone());
    let a2 = app.clone();
    dialog.on_answer(move |k, t| {
        if let Some(c) = a2.borrow_mut().converting.as_mut() {
            c.answers.insert(k.to_string(), t.to_string());
        }
    });
    let a2 = app.clone();
    dialog.on_go(move || try_convert(&a2, true));
    let a2 = app.clone();
    dialog.on_cancel(move || {
        if let Some(c) = a2.borrow_mut().converting.take() {
            let _ = c.dialog.hide();
        }
    });
    let _ = dialog.show();
    app.borrow_mut().converting = Some(Converting {
        key,
        target,
        answers: Answers::new(),
        outcome: Outcome::default(),
        dialog,
    });
    try_convert(app, false);
}

/// Tries the conversion being set up, and takes its result if it went
/// through and `take` says to.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `take` - Whether to take the result if there is one.
fn try_convert(app: &Shared, take: bool) {
    let mut a = app.borrow_mut();
    let Some(mut c) = a.converting.take() else {
        return;
    };
    let Some(d) = a
        .wins
        .iter()
        .find(|w| w.key == c.key)
        .and_then(|w| doc_index(&a, w))
    else {
        return;
    };
    let had = c.outcome.doc.is_some();
    c.outcome = convert(&a.session.docs[d].doc, c.target, &c.answers);
    let o = &c.outcome;
    // The person must have seen what is lost before it is taken: a result
    // that appears only now, after answers, is shown before it is taken.
    if take
        && had
        && o.done()
        && (o.lost.is_empty() || c.dialog.get_accept_loss())
    {
        let label = format!("convert to XTCE {}", c.target);
        let r = a
            .session
            .take_conversion(d, o.doc.as_ref().unwrap(), &label);
        let msg = match r {
            Ok(()) => {
                format!("Converted to XTCE {}; Undo converts it back", c.target)
            }
            Err(e) => e,
        };
        let _ = c.dialog.hide();
        a.last_change = Instant::now();
        if let Some(w) = a.wins.iter_mut().find(|w| w.key == c.key) {
            w.window.set_status(msg.into());
            w.selected = None;
        }
        drop(a);
        refresh_all(app);
        return;
    }
    let mut summary = String::new();
    if o.done() {
        summary.push_str("The conversion can be made.\n\n");
    }
    for (title, list) in [
        ("Refused, so the conversion cannot be made", &o.refused),
        ("Lost: what the other version cannot say", &o.lost),
        ("Changed", &o.changed),
    ] {
        if !list.is_empty() {
            summary.push_str(&format!("{title} ({}):\n", list.len()));
            for l in list {
                summary.push_str(&format!("  - {l}\n"));
            }
            summary.push('\n');
        }
    }
    if !o.needs.is_empty() {
        summary.push_str("Answers are needed below before it can be made.\n");
    }
    let needs: Vec<NeedRow> = o
        .needs
        .iter()
        .map(|n| NeedRow {
            key: n.key.clone().into(),
            question: n.question.clone().into(),
            answer: c
                .answers
                .get(&n.key)
                .cloned()
                .or_else(|| n.suggestion.clone())
                .unwrap_or_default()
                .into(),
        })
        .collect();
    for n in &o.needs {
        if let Some(s) = &n.suggestion {
            c.answers.entry(n.key.clone()).or_insert(s.clone());
        }
    }
    c.dialog.set_summary(summary.into());
    c.dialog.set_needs(ModelRc::new(VecModel::from(needs)));
    c.dialog.set_loses(!o.lost.is_empty());
    c.dialog.set_refused(!o.refused.is_empty());
    a.converting = Some(c);
}

/// Shows the document's text in the Source tab.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn load_source(app: &Shared, key: u64) {
    let a = app.borrow();
    let Some(w) = a.wins.iter().find(|w| w.key == key) else {
        return;
    };
    if let Some(d) = doc_index(&a, w) {
        w.window.set_source(a.session.docs[d].doc.write().into());
    }
}

/// Takes the Source tab's text as the document.
///
/// # Arguments
///
/// * `app`  - The editor.
/// * `key`  - The window's key.
/// * `text` - The text.
fn apply_source(app: &Shared, key: u64, text: SharedString) {
    let mut a = app.borrow_mut();
    let Some(w) = a.wins.iter().find(|w| w.key == key) else {
        return;
    };
    let Some(d) = doc_index(&a, w) else {
        return;
    };
    let msg = match a.session.replace_text(d, &text, "edit the source") {
        Ok(()) => {
            a.last_change = Instant::now();
            "The source was taken".to_string()
        }
        Err(e) => e,
    };
    if let Some(w) = a.wins.iter_mut().find(|w| w.key == key) {
        w.window.set_status(msg.into());
        w.selected = None;
    }
    drop(a);
    refresh_all(app);
}

/// The mission's documents, written for the parser.
///
/// # Arguments
///
/// * `a` - The editor.
///
/// # Returns
///
/// Where they were written.
///
/// # Errors
///
/// Says why they could not be.
fn mission(a: &App) -> Result<codec::Written, String> {
    let docs: Vec<(String, &crate::tree::Document)> = a
        .session
        .docs
        .iter()
        .map(|o| (o.path.display().to_string(), &o.doc))
        .collect();
    let refs: Vec<(&str, &crate::tree::Document)> =
        docs.iter().map(|(n, d)| (n.as_str(), *d)).collect();
    codec::write(&refs, &a.readings)
}

/// Shows Tools > Readings: the readings the parser is given, to see and
/// change.  OK takes them if the parser would, keeps them in the settings
/// and closes the dialog; if it would not, the dialog stays open and says
/// why.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key, whose status line says what happened.
fn show_readings(app: &Shared, key: u64) {
    if let Some(d) = &app.borrow().readings_dialog {
        let _ = d.show();
        return;
    }
    let d = ReadingsDialog::new().expect("the dialog can be made");
    {
        let a = app.borrow();
        d.set_resolve_open(a.readings.resolve_open.join("\n").into());
        d.set_match_implementation(
            a.readings.match_implementation.join("\n").into(),
        );
        d.set_allow_behaviour(a.readings.allow_behaviour.join("\n").into());
    }
    let a2 = app.clone();
    let weak = d.as_weak();
    d.on_done(move |ok| {
        let Some(d) = weak.upgrade() else {
            return;
        };
        if ok {
            let resolve = d.get_resolve_open();
            let matched = d.get_match_implementation();
            let allowed = d.get_allow_behaviour();
            match settings::Readings::parse_lines(
                resolve.as_str(),
                matched.as_str(),
                allowed.as_str(),
            ) {
                Ok(r) => {
                    let msg = set_readings(&a2, r);
                    status_of(&a2, key, &msg);
                }
                Err(e) => {
                    d.set_error(e.into());
                    return;
                }
            }
        }
        let _ = d.hide();
        a2.borrow_mut().readings_dialog = None;
    });
    let _ = d.show();
    app.borrow_mut().readings_dialog = Some(d);
}

/// Puts readings the parser takes in effect, and keeps them in the
/// settings.
///
/// # Arguments
///
/// * `app`      - The editor.
/// * `readings` - The readings.
///
/// # Returns
///
/// What to say in the status line.
fn set_readings(app: &Shared, readings: settings::Readings) -> String {
    let mut a = app.borrow_mut();
    a.readings = readings.clone();
    // Taken only once the parser takes them, so they resolve.
    a.session
        .set_resolutions(readings.resolutions().unwrap_or_default());
    let n = readings.resolve_open.len()
        + readings.match_implementation.len()
        + readings.allow_behaviour.len();
    let msg = match keep(&mut a, |s| s.readings = readings) {
        Ok(()) if n == 0 => {
            "No readings: tcs-xtce refuses what XTCE leaves open".to_string()
        }
        Ok(()) if n == 1 => "1 reading is given to tcs-xtce".to_string(),
        Ok(()) => format!("{n} readings are given to tcs-xtce"),
        Err(e) => {
            format!("The readings are in effect, but could not be kept: {e}")
        }
    };
    drop(a);
    refresh_all(app);
    msg
}

/// Shows each packet's layout, as the parser lays it out.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn show_layout(app: &Shared, key: u64) {
    let r = mission(&app.borrow()).and_then(|m| codec::size_report(&m));
    match r {
        Ok(report) => {
            let packets: Vec<PacketRow> = codec::layouts(&report)
                .into_iter()
                .map(|l| {
                    let mut off = 0u64;
                    let fields: Vec<FieldRow> = l
                        .fields
                        .iter()
                        .map(|f| {
                            let r = FieldRow {
                                name: f.name.clone().into(),
                                bits: f.bits as i32,
                                offset: off as i32,
                                note: f.note.clone().into(),
                            };
                            off += f.bits;
                            r
                        })
                        .collect();
                    PacketRow {
                        name: l.name.into(),
                        size: l.size.into(),
                        fields: ModelRc::new(VecModel::from(fields)),
                        total: off as i32,
                    }
                })
                .collect();
            let w = LayoutWindow::new().expect("the window can be made");
            w.set_note(
                "Each field at its place, as the tcs-xtce parser lays the \
                 packet out.  A field there only when a condition holds is \
                 drawn where it goes when it is there."
                    .into(),
            );
            w.set_packets(ModelRc::new(VecModel::from(packets)));
            let _ = w.show();
            app.borrow_mut().layouts.push(w);
            show_text(app, "Size report", &report);
        }
        Err(e) => status_of(app, key, &e),
    }
}

/// Shows a message in one window's status line.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
/// * `msg` - The message.
fn status_of(app: &Shared, key: u64, msg: &str) {
    if let Some(w) = app.borrow().wins.iter().find(|w| w.key == key) {
        w.window.set_status(msg.into());
    }
}

/// Opens the encode and decode window for the mission.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn show_tester(app: &Shared, key: u64) {
    let made = mission(&app.borrow()).and_then(codec::Tester::new);
    let t = match made {
        Ok(t) => Arc::new(t),
        Err(e) => return status_of(app, key, &e),
    };
    let listing = match t.list() {
        Ok(l) => l,
        Err(e) => return status_of(app, key, &e),
    };
    // The listing: a packet's line, then its fields' lines.
    let mut packets: Vec<(String, Vec<String>)> = Vec::new();
    for line in listing.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        match parts.as_slice() {
            ["PACKET", n] => packets.push((n.to_string(), Vec::new())),
            ["FIELD", f, ty] => {
                if let Some(p) = packets.last_mut() {
                    p.1.push(format!("{f}: {ty}"));
                }
            }
            _ => {}
        }
    }
    let w = TesterWindow::new().expect("the window can be made");
    let names: Vec<SharedString> =
        packets.iter().map(|p| p.0.clone().into()).collect();
    w.set_packets(ModelRc::new(VecModel::from(names)));
    if let Some(p) = packets.first() {
        w.set_chosen(p.0.clone().into());
        w.set_fields(p.1.join("\n").into());
    }
    let weak = w.as_weak();
    let fields = packets.clone();
    w.on_pick(move |name| {
        if let (Some(w), Some(p)) =
            (weak.upgrade(), fields.iter().find(|p| p.0 == name.as_str()))
        {
            w.set_fields(p.1.join("\n").into());
        }
    });
    let weak = w.as_weak();
    let t2 = t.clone();
    w.on_encode(move |p, v| {
        if let Some(w) = weak.upgrade() {
            match t2.encode(&p, &v) {
                Ok(hex) => {
                    w.set_hex(hex.clone().into());
                    w.set_result(format!("Encoded: {hex}").into());
                }
                Err(e) => w.set_result(format!("Not encoded: {e}").into()),
            }
        }
    });
    let weak = w.as_weak();
    let t2 = t.clone();
    w.on_decode(move |p, h| {
        if let Some(w) = weak.upgrade() {
            w.set_result(match t2.decode(&p, &h) {
                Ok(text) => text.into(),
                Err(e) => format!("Not decoded: {e}").into(),
            });
        }
    });
    let _ = w.show();
    app.borrow_mut().testers.push((w, t));
}

/// Compares the window's document with a file, asking which.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn compare(app: &Shared, key: u64) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("XTCE", &["xtce", "xml"])
        .pick_file()
    else {
        return;
    };
    let r = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| {
            crate::tree::Document::parse(&t).map_err(|e| e.to_string())
        });
    let other = match r {
        Ok(d) => d,
        Err(e) => {
            return status_of(app, key, &format!("{}: {e}", path.display()))
        }
    };
    let body = {
        let a = app.borrow();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return;
        };
        let Some(d) = doc_index(&a, w) else {
            return;
        };
        let diffs = tools::diff(&other, &a.session.docs[d].doc);
        if diffs.is_empty() {
            "They mean the same: they differ, if at all, only in comments, \
             layout, attribute order and the order of sets."
                .to_string()
        } else {
            format!(
                "From {} to this document:\n\n{}",
                path.display(),
                diffs.join("\n")
            )
        }
    };
    show_text(app, "Comparison", &body);
}

/// Shows the document's digest.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn digest(app: &Shared, key: u64) {
    let body = {
        let a = app.borrow();
        let Some(w) = a.wins.iter().find(|w| w.key == key) else {
            return;
        };
        let Some(d) = doc_index(&a, w) else {
            return;
        };
        match tools::digest(&a.session.docs[d].doc) {
            Ok(h) => format!(
                "{h}\n\nThe SHA-256 digest of what this document means, as \
                 xtce-digest computes it: two programs built from documents \
                 with the same digest agree on every packet."
            ),
            Err(e) => e,
        }
    };
    show_text(app, "Digest", &body);
}

/// Opens the specification at the selected element.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn spec(app: &Shared, key: u64) {
    let r = {
        let a = app.borrow();
        let Some((d, id)) = selection(&a, key) else {
            return;
        };
        let o = &a.session.docs[d];
        let name = o
            .doc
            .element(id)
            .map(|e| e.local().to_string())
            .unwrap_or_default();
        (o.report.version.unwrap_or(Version::NEWEST), name)
    };
    let (version, name) = r;
    let show = move |app: &Shared, pdf: PathBuf| {
        if let Err(e) = tools::show_spec(&pdf, &name) {
            status_of(app, key, &e);
        }
    };
    match tools::spec_file(version) {
        Err(e) => status_of(app, key, &e),
        Ok(Ok(pdf)) => show(app, pdf),
        Ok(Err(m)) => {
            after_download(app, m, tools::download_spec, show);
        }
    }
}

/// Asks what to find, and selects the first element, from the top of the
/// window's document, whose name holds it.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn find(app: &Shared, key: u64) {
    let start = app.borrow().finding.clone();
    input(
        app,
        "Find the elements whose name holds (in any case):",
        &start,
        move |app, text| {
            app.borrow_mut().finding = text;
            find_after(app, key, None);
        },
    );
}

/// Selects the next element, after the one selected, whose name holds
/// what Find was last asked for, coming round to the top after the last;
/// asks what to find if Find has not been asked yet.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn find_next(app: &Shared, key: u64) {
    if app.borrow().finding.is_empty() {
        return find(app, key);
    }
    let after = selection(&app.borrow(), key).map(|(_, id)| id);
    find_after(app, key, after);
}

/// Selects and shows the next element in the window's document whose
/// name holds what is being found, or says there is none.
///
/// # Arguments
///
/// * `app`   - The editor.
/// * `key`   - The window's key.
/// * `after` - The element to look after, or `None` to look from the
///             top.
fn find_after(app: &Shared, key: u64, after: Option<Id>) {
    let (found, finding) = {
        let a = app.borrow();
        let Some(d) = a
            .wins
            .iter()
            .find(|w| w.key == key)
            .and_then(|w| doc_index(&a, w))
        else {
            return;
        };
        let doc = &a.session.docs[d].doc;
        let found = find::next(doc.root(), &a.finding, after).map(|id| {
            let e = doc.element(id);
            let what = e.map_or(String::new(), |e| {
                format!("{} {}", e.local(), e.get("name").unwrap_or_default())
            });
            (Loc { doc: d, id }, what)
        });
        (found, a.finding.clone())
    };
    match found {
        Some((loc, what)) => {
            reveal(app, loc);
            status_of(
                app,
                key,
                &format!("Found {what}; Edit > Find next finds the next"),
            );
        }
        None => status_of(
            app,
            key,
            &format!("No element's name holds \"{finding}\""),
        ),
    }
}

/// Opens every element of the window's document, so that the outline
/// shows them all.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn expand_all(app: &Shared, key: u64) {
    reshape(app, key, |doc, w| {
        w.open.extend(doc.root().in_order().iter().map(|e| e.id));
    });
}

/// Closes every element of the window's document but the root, so that
/// the outline shows what a document just opened shows.  A selection
/// that is closed away moves to the row above it that is still shown.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key.
fn collapse_all(app: &Shared, key: u64) {
    reshape(app, key, |doc, w| {
        w.open.clear();
        w.open.insert(doc.root().id);
        if let Some(sel) = w.selected {
            // The first row on the way down to the selection that is
            // closed is the last shown; the selection itself if none is.
            let chain = doc.ancestry(sel);
            let shown = chain
                .iter()
                .copied()
                .find(|at| *at == sel || !w.open.contains(at))
                .unwrap_or(sel);
            if shown != sel {
                w.selected = Some(shown);
                w.marked = vec![RowKey::Node(shown)];
            }
        }
    });
}

/// Opens the editor's manual in the desktop's browser: the copy on this
/// machine if there is one, or else the one on the web.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `key` - The window's key, whose status line says what was opened.
fn show_manual(app: &Shared, key: u64) {
    let target = help::manual(&help::Whence::here(), std::path::Path::is_file);
    let msg = match tools::open_with_desktop(target.as_ref()) {
        Ok(()) => format!("Opening {target}"),
        Err(e) => format!("The manual, {target}, could not be opened: {e}"),
    };
    status_of(app, key, &msg);
}

/// Shows the editor's name, version and license.
///
/// # Arguments
///
/// * `app` - The editor.
/// * `_`   - The window's key; what is shown is the editor's.
fn show_about(app: &Shared, _: u64) {
    ask(app, &help::about(), &["OK"], |_, _| {});
}

/// The manual's screenshots, which `make screenshots` makes: the windows
/// drawn by Slint's software renderer, without a display.
#[cfg(test)]
#[path = "gui_shots.rs"]
mod shots;

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    /// The reading the shipped missions' absolute paths need: their first
    /// name is a root's (undefined 101).
    const ROOT_NAMED: &str = "absolute-path:root-named";

    /// Copies shipped documents into a directory of their own and opens
    /// the editor on them, its windows drawn by Slint's testing backend.
    ///
    /// # Arguments
    ///
    /// * `files` - The documents' paths from the top of the repository.
    ///
    /// # Returns
    ///
    /// The editor, and the directory, which is removed when it is dropped.
    fn editor(files: &[&str]) -> (Shared, tempfile::TempDir) {
        editor_reading(files, None)
    }

    /// Starts the editor on copies of documents, as [`editor`] does,
    /// with `--resolve-open` values.
    ///
    /// # Arguments
    ///
    /// * `files`    - The documents' paths from the top of the repository.
    /// * `readings` - The `--resolve-open` values, or `None` for none.
    ///
    /// # Returns
    ///
    /// The editor, and the directory, which is removed when it is
    /// dropped.
    fn editor_reading(
        files: &[&str],
        readings: Option<&str>,
    ) -> (Shared, tempfile::TempDir) {
        i_slint_backend_testing::init_no_event_loop();
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Vec::new();
        for f in files {
            let from = format!("{}/../{f}", env!("CARGO_MANIFEST_DIR"));
            let to = dir
                .path()
                .join(std::path::Path::new(f).file_name().unwrap());
            std::fs::copy(from, &to).unwrap();
            paths.push(to.display().to_string());
        }
        // Settings of their own, so that the tests neither read nor write
        // the person's.
        let opening = crate::cli::Opening {
            files: paths,
            resolve_open: readings.map(|r| vec![r.to_string()]),
            ..Default::default()
        };
        let app = start(&opening, Some(dir.path().join("settings"))).unwrap();
        app.borrow_mut().session.state_dir = Some(dir.path().join("state"));
        (app, dir)
    }

    /// A window's document window, by its place among the windows.
    ///
    /// # Arguments
    ///
    /// * `app` - The editor.
    /// * `i`   - The window's place.
    ///
    /// # Returns
    ///
    /// The window.
    fn win(app: &Shared, i: usize) -> DocWindow {
        app.borrow().wins[i].window.clone_strong()
    }

    /// The labels of a window's outline rows.
    ///
    /// # Arguments
    ///
    /// * `w` - The window.
    ///
    /// # Returns
    ///
    /// The labels of the element rows, with their ids.
    fn rows(w: &DocWindow) -> Vec<(i32, String)> {
        w.get_rows()
            .iter()
            .filter(|r| r.kind == "element")
            .map(|r| (r.id, r.label.to_string()))
            .collect()
    }

    /// Selects an element's row, as a click on its name does.
    ///
    /// # Arguments
    ///
    /// * `w`  - The window.
    /// * `id` - The element.
    fn select(w: &DocWindow, id: i32) {
        let index = w
            .get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == id)
            .expect("the element is shown")
            .index;
        w.invoke_pick(index, false, false);
    }

    /// The depths of the element rows shown.
    ///
    /// # Arguments
    ///
    /// * `w` - The window.
    ///
    /// # Returns
    ///
    /// The deepest.
    fn deepest(w: &DocWindow) -> i32 {
        w.get_rows()
            .iter()
            .filter(|r| r.kind == "element")
            .map(|r| r.depth)
            .max()
            .unwrap()
    }

    /// Opens every row of a window's outline, so all are shown, as View >
    /// Expand all does.
    ///
    /// # Arguments
    ///
    /// * `app` - The editor.
    /// * `i`   - The window's place.
    fn open_all(app: &Shared, i: usize) {
        win(app, i).invoke_expand_all();
    }

    /// The id of the row whose label starts with a text.
    ///
    /// # Arguments
    ///
    /// * `w`    - The window.
    /// * `text` - The start of the label.
    ///
    /// # Returns
    ///
    /// The row's id.
    fn row(w: &DocWindow, text: &str) -> i32 {
        rows(w)
            .into_iter()
            .find(|(_, l)| l.starts_with(text))
            .unwrap_or_else(|| panic!("no row {text}: {:?}", rows(w)))
            .0
    }

    /// Adds an element's row to the selection, as a Ctrl+click on its
    /// name does.
    ///
    /// # Arguments
    ///
    /// * `w`  - The window.
    /// * `id` - The element.
    fn add(w: &DocWindow, id: i32) {
        let index = w
            .get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == id)
            .expect("the element is shown")
            .index;
        w.invoke_pick(index, false, true);
    }

    /// The labels of the element rows that start with a text, in order.
    ///
    /// # Arguments
    ///
    /// * `w`    - The window.
    /// * `text` - The start of the labels.
    ///
    /// # Returns
    ///
    /// The labels.
    fn labels(w: &DocWindow, text: &str) -> Vec<String> {
        rows(w)
            .into_iter()
            .map(|(_, l)| l)
            .filter(|l| l.starts_with(text))
            .collect()
    }

    /// Answers the last question asked, as a click on one of its buttons
    /// does.
    ///
    /// # Arguments
    ///
    /// * `app` - The editor.
    /// * `i`   - The button's place: 0 for the first.
    ///
    /// # Returns
    ///
    /// The question.
    fn answer(app: &Shared, i: i32) -> String {
        let d = app.borrow().asks.last().expect("a question").clone_strong();
        let q = d.get_message().to_string();
        d.invoke_chosen(i);
        q
    }

    #[test]
    fn deletes_every_selected_row_as_one_step() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let before = labels(&w, "Parameter ");
        select(&w, row(&w, "Parameter  BusVoltage"));
        add(&w, row(&w, "Parameter  HeaterOn"));
        w.invoke_delete_selected();
        // The container names both, so the editor asks first; Cancel
        // leaves them.
        let q = answer(&app, 2);
        assert!(q.contains("2 elements are still named by 3"), "{q}");
        assert!(q.contains("HeaterOn: housekeeping.xtce line"), "{q}");
        assert_eq!(labels(&w, "Parameter "), before);
        w.invoke_delete_selected();
        answer(&app, 0);
        let after = labels(&w, "Parameter ");
        assert_eq!(after.len(), before.len() - 2, "{after:?}");
        assert!(!after.iter().any(|l| l.ends_with("HeaterOn")));
        assert!(!after.iter().any(|l| l.ends_with("BusVoltage")));
        w.invoke_undo();
        assert_eq!(labels(&w, "Parameter "), before);
        assert_eq!(w.get_undo_label(), "");
    }

    #[test]
    fn moves_a_run_of_selected_rows_as_a_block() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let before = labels(&w, "Parameter ");
        select(&w, row(&w, "Parameter  HeaterOn"));
        add(&w, row(&w, "Parameter  Temperature"));
        w.invoke_move_up();
        let names: Vec<String> = labels(&w, "Parameter ")
            .iter()
            .map(|l| l.rsplit(' ').next().unwrap().to_string())
            .collect();
        assert_eq!(
            names,
            [
                "HeaterOn",
                "Temperature",
                "PacketLength",
                "BusVoltage",
                "HeaterPower"
            ],
        );
        w.invoke_move_down();
        w.invoke_move_down();
        let names: Vec<String> = labels(&w, "Parameter ")
            .iter()
            .map(|l| l.rsplit(' ').next().unwrap().to_string())
            .collect();
        assert_eq!(
            names,
            [
                "PacketLength",
                "BusVoltage",
                "HeaterOn",
                "Temperature",
                "HeaterPower"
            ],
        );
        w.invoke_undo();
        w.invoke_undo();
        w.invoke_undo();
        assert_eq!(labels(&w, "Parameter "), before);
    }

    /// The names of the parameters, in order.
    ///
    /// # Arguments
    ///
    /// * `w` - The window.
    ///
    /// # Returns
    ///
    /// The names.
    fn params(w: &DocWindow) -> Vec<String> {
        labels(w, "Parameter ")
            .iter()
            .map(|l| l.rsplit(' ').next().unwrap().to_string())
            .collect()
    }

    /// The place of an element's row in the outline.
    ///
    /// # Arguments
    ///
    /// * `w`  - The window.
    /// * `id` - The element.
    ///
    /// # Returns
    ///
    /// The row's index.
    fn index_of(w: &DocWindow, id: i32) -> i32 {
        w.get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == id)
            .expect("the element is shown")
            .index
    }

    #[test]
    fn moves_up_and_down_only_a_run_of_siblings() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        select(&w, row(&w, "Parameter  HeaterOn"));
        add(&w, row(&w, "Parameter  Temperature"));
        assert!(w.get_can_move());
        add(&w, row(&w, "Parameter  HeaterPower"));
        assert!(!w.get_can_move(), "not next to each other");
        assert!(w.get_can_delete() && w.get_can_copy());
        select(&w, row(&w, "Parameter  HeaterOn"));
        add(&w, row(&w, "FloatParameterType  PowerType"));
        assert!(!w.get_can_move(), "under two parents");
        assert!(w.get_can_delete(), "but they can be deleted");
        select(&w, row(&w, "SpaceSystem"));
        assert!(!w.get_can_delete() && w.get_can_copy());
    }

    #[test]
    fn copies_and_pastes_where_the_schema_allows() {
        let (app, _dir) = editor(&[
            "examples/housekeeping/housekeeping.xtce",
            "examples/split-mission/rover.xtce",
        ]);
        let (w, rover) = (win(&app, 0), win(&app, 1));
        open_all(&app, 0);
        open_all(&app, 1);
        select(&w, row(&w, "Parameter  HeaterOn"));
        assert!(!w.get_paste_after(), "nothing copied yet");
        w.invoke_copy();
        assert!(w.get_status().starts_with("Copied Parameter HeaterOn"));
        assert!(w.get_paste_before() && w.get_paste_after());
        assert!(!w.get_paste_into(), "a Parameter holds no Parameter");
        select(&w, row(&w, "FloatParameterType  PowerType"));
        assert!(!w.get_paste_after(), "not among the types");
        // Pasted all the same, it is refused, saying why.
        w.invoke_paste(1);
        assert!(
            w.get_status().contains("does not allow"),
            "{}",
            w.get_status()
        );
        // XTCE gives each parameter of a SpaceSystem its own name, so a
        // copy beside the original is refused.
        select(&w, row(&w, "ParameterSet"));
        assert!(w.get_paste_into());
        w.invoke_paste_here();
        assert!(
            w.get_status().contains("has the name of another"),
            "{}",
            w.get_status()
        );
        assert_eq!(params(&w).len(), 5);
        // In another document's SpaceSystem, it goes in.
        select(&rover, row(&rover, "ParameterSet"));
        rover.invoke_paste_here();
        assert_eq!(
            rover.get_undo_label(),
            "paste Parameter HeaterOn into ParameterSet"
        );
        let names = params(&rover);
        assert_eq!(names.last().unwrap(), "HeaterOn", "{names:?}");
        let sel: Vec<_> =
            rover.get_rows().iter().filter(|r| r.selected).collect();
        assert_eq!(sel.len(), 1);
        assert_eq!(sel[0].label, "Parameter  HeaterOn");
        rover.invoke_undo();
        assert!(!params(&rover).contains(&"HeaterOn".to_string()));
    }

    #[test]
    fn cut_and_paste_is_one_move() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let before = params(&w);
        select(&w, row(&w, "Parameter  HeaterOn"));
        w.invoke_cut();
        assert_eq!(w.get_undo_label(), "cut Parameter HeaterOn");
        assert!(
            w.get_status().contains("name nothing until"),
            "{}",
            w.get_status()
        );
        select(&w, row(&w, "Parameter  HeaterPower"));
        w.invoke_paste(1);
        assert_eq!(
            w.get_undo_label(),
            "move Parameter HeaterOn after Parameter HeaterPower"
        );
        assert_eq!(
            params(&w),
            [
                "PacketLength",
                "Temperature",
                "BusVoltage",
                "HeaterPower",
                "HeaterOn"
            ]
        );
        assert!(w.get_problems_title().contains("0 warning"));
        // One step: one Undo puts it back, and there is no cut to undo.
        w.invoke_undo();
        assert_eq!(params(&w), before);
        assert_eq!(w.get_undo_label(), "");
        // Pasted again, the clipboard gives a copy, which XTCE refuses
        // beside the original.
        w.invoke_redo();
        select(&w, row(&w, "Parameter  PacketLength"));
        w.invoke_paste(0);
        assert!(
            w.get_status().contains("has the name of another"),
            "{}",
            w.get_status()
        );
    }

    #[test]
    fn a_move_to_another_document_keeps_references_whole() {
        // The mission's absolute paths start with a root's name
        // (undefined 101).
        let (app, _dir) = editor_reading(
            &[
                "examples/split-mission/dt.xtce",
                "examples/split-mission/pus.xtce",
                "examples/split-mission/rover.xtce",
            ],
            Some(ROOT_NAMED),
        );
        let (dt, pus, rover) = (win(&app, 0), win(&app, 1), win(&app, 2));
        open_all(&app, 0);
        open_all(&app, 2);
        select(&dt, row(&dt, "IntegerParameterType  uint16"));
        dt.invoke_cut();
        select(&rover, row(&rover, "ParameterTypeSet"));
        rover.invoke_paste(2);
        let label = rover.get_undo_label().to_string();
        assert_eq!(
            label,
            "move IntegerParameterType uint16 into ParameterTypeSet"
        );
        assert!(
            rover.get_status().contains("reference(s) written again"),
            "{}",
            rover.get_status()
        );
        // One step in each document it changed.
        assert_eq!(dt.get_undo_label(), label);
        assert_eq!(pus.get_undo_label(), label);
        for w in [&dt, &pus, &rover] {
            assert!(
                w.get_problems_title().contains("0 error(s), 0 warning"),
                "{}",
                w.get_problems_title()
            );
        }
        rover.invoke_undo();
        assert!(dt.get_undo_label().is_empty());
        assert!(rows(&dt).iter().any(|(_, l)| l.ends_with(" uint16")));
    }

    #[test]
    fn drops_rows_only_where_the_schema_allows() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        select(&w, row(&w, "Parameter  HeaterOn"));
        add(&w, row(&w, "Parameter  Temperature"));
        let power = index_of(&w, row(&w, "Parameter  HeaterPower"));
        let ok = w.invoke_drop_what(power, 1, false, -1);
        assert!(ok.ok, "{}", ok.words);
        assert_eq!(ok.words, "move 2 elements after Parameter HeaterPower");
        let types = index_of(&w, row(&w, "FloatParameterType  PowerType"));
        let no = w.invoke_drop_what(types, 1, false, -1);
        assert!(
            !no.ok && no.words.contains("does not allow"),
            "{}",
            no.words
        );
        let own = index_of(&w, row(&w, "Parameter  HeaterOn"));
        assert!(!w.invoke_drop_what(own, 2, false, -1).ok);
        // By the grip of a row not selected, that row alone is dragged.
        let first = index_of(&w, row(&w, "Parameter  PacketLength"));
        let alone = w.invoke_drop_what(power, 1, false, first);
        assert_eq!(
            alone.words,
            "move Parameter PacketLength after Parameter HeaterPower"
        );
        // By the grip of a selected row, the selection is.
        let by = w.invoke_drop_what(power, 1, false, own);
        assert_eq!(by.words, "move 2 elements after Parameter HeaterPower");
        w.invoke_drop_rows(power, 1, false, -1);
        assert_eq!(
            params(&w),
            [
                "PacketLength",
                "BusVoltage",
                "HeaterPower",
                "HeaterOn",
                "Temperature"
            ]
        );
        assert_eq!(
            w.get_undo_label(),
            "move 2 elements after Parameter HeaterPower"
        );
        let marked = w.get_rows().iter().filter(|r| r.marked).count();
        assert_eq!(marked, 2);
        w.invoke_undo();
        assert_eq!(params(&w)[1], "HeaterOn");
    }

    #[test]
    fn a_drag_with_ctrl_held_copies() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let entries = || -> Vec<(i32, String)> {
            w.get_rows()
                .iter()
                .filter(|r| r.kind == "element")
                .filter(|r| r.label == "ParameterRefEntry")
                .map(|r| (r.id, r.label.to_string()))
                .collect()
        };
        let before = entries();
        assert_eq!(before.len(), 5);
        select(&w, before[1].0);
        let last = index_of(&w, before[4].0);
        // Moving it after the last entry, or copying it there.
        let moving = w.invoke_drop_what(last, 1, false, -1);
        assert_eq!(
            moving.words,
            "move ParameterRefEntry after ParameterRefEntry"
        );
        let copying = w.invoke_drop_what(last, 1, true, -1);
        assert!(copying.ok, "{}", copying.words);
        assert_eq!(
            copying.words,
            "copy ParameterRefEntry after ParameterRefEntry"
        );
        // A copy may go beside what it copies; a move there does nothing.
        let own = index_of(&w, before[1].0);
        assert!(!w.invoke_drop_what(own, 0, false, -1).ok);
        assert!(w.invoke_drop_what(own, 0, true, -1).ok);
        w.invoke_drop_rows(last, 1, true, -1);
        let after = entries();
        assert_eq!(after.len(), 6);
        assert_eq!(after[1].0, before[1].0, "the original stays");
        assert_eq!(
            w.get_undo_label(),
            "copy ParameterRefEntry after ParameterRefEntry"
        );
        let sel: Vec<i32> = w
            .get_rows()
            .iter()
            .filter(|r| r.selected)
            .map(|r| r.id)
            .collect();
        assert_eq!(sel, [after[5].0], "the copy is selected");
        w.invoke_undo();
        assert_eq!(entries(), before);
    }

    #[test]
    fn a_pasted_copy_keeps_its_references_naming_what_they_named() {
        // The mission's absolute paths start with a root's name
        // (undefined 101).
        let (app, _dir) = editor_reading(
            &[
                "examples/split-mission/dt.xtce",
                "examples/split-mission/pus.xtce",
                "examples/split-mission/rover.xtce",
            ],
            Some(ROOT_NAMED),
        );
        let (pus, rover) = (win(&app, 1), win(&app, 2));
        open_all(&app, 1);
        open_all(&app, 2);
        let original = app.borrow().session.docs[2].doc.write();
        select(&rover, row(&rover, "Parameter  battery"));
        rover.invoke_copy();
        select(&pus, row(&pus, "ParameterSet"));
        pus.invoke_paste(2);
        assert_eq!(
            pus.get_undo_label(),
            "paste Parameter battery into ParameterSet"
        );
        assert!(
            pus.get_status().contains("1 reference(s) written again"),
            "{}",
            pus.get_status()
        );
        let text = app.borrow().session.docs[1].doc.write();
        assert!(
            text.contains("name=\"battery\" parameterTypeRef=\"/Rover/volts\""),
            "{text}"
        );
        assert!(pus.get_problems_title().contains("0 error(s), 0 warning"));
        // The original, and its document, are as they were.
        assert_eq!(app.borrow().session.docs[2].doc.write(), original);
        assert!(rover.get_undo_label().is_empty());
        pus.invoke_undo();
        assert!(!app.borrow().session.docs[1].doc.write().contains("battery"));
    }

    #[test]
    fn edits_are_held_to_the_version_and_undone() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        let root = row(&w, "SpaceSystem");
        select(&w, root);
        w.invoke_set_attr(root, "name".into(), "a b".into());
        assert!(
            w.get_status().contains("does not allow"),
            "{}",
            w.get_status()
        );
        assert_eq!(w.get_undo_label(), "");
        w.invoke_set_attr(root, "shortDescription".into(), "the probe".into());
        assert_eq!(w.get_undo_label(), "set shortDescription");
        assert!(w.get_dirty());
        w.invoke_undo();
        assert_eq!(w.get_undo_label(), "");
        assert_eq!(w.get_redo_label(), "set shortDescription");
    }

    #[test]
    fn attributes_are_added_edited_and_removed() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        let root = row(&w, "SpaceSystem");
        select(&w, root);
        // The attributes shown in the root's row, by name.
        let attrs = |w: &DocWindow| -> Vec<String> {
            w.get_rows()
                .iter()
                .find(|r| r.kind == "element" && r.id == root)
                .expect("the root's row")
                .attrs
                .iter()
                .map(|a| a.name.to_string())
                .collect()
        };
        let text = |app: &Shared| app.borrow().session.docs[0].doc.write();
        // The root's row offers the attributes it may be given, for its
        // right-click menu, and shows those it has.
        let addable: Vec<String> = w
            .get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == root)
            .expect("the root's row")
            .choices
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert!(addable.contains(&"operationalStatus".into()), "{addable:?}");
        assert!(attrs(&w).contains(&"name".into()), "{:?}", attrs(&w));
        assert!(!attrs(&w).contains(&"operationalStatus".into()));

        // Adding shows a field, and the document changes only once it
        // is given a value.
        w.invoke_add_attr(root, "operationalStatus".into());
        assert!(attrs(&w).contains(&"operationalStatus".into()));
        assert!(!text(&app).contains("operationalStatus"));
        assert_eq!(w.get_undo_label(), "");
        w.invoke_set_attr(root, "operationalStatus".into(), "test".into());
        assert!(text(&app).contains("operationalStatus=\"test\""));
        assert_eq!(w.get_undo_label(), "set operationalStatus");

        // Editing it again changes the value in place.
        w.invoke_set_attr(root, "operationalStatus".into(), "flight".into());
        assert!(text(&app).contains("operationalStatus=\"flight\""));
        assert!(!text(&app).contains("\"test\""));

        // Remove takes it out, and Undo puts it back.
        w.invoke_remove_attr(root, "operationalStatus".into());
        assert!(!text(&app).contains("operationalStatus"));
        assert_eq!(w.get_undo_label(), "remove operationalStatus");
        w.invoke_undo();
        assert!(text(&app).contains("operationalStatus=\"flight\""));

        // A required attribute is kept.
        w.invoke_remove_attr(root, "name".into());
        assert!(text(&app).contains("<SpaceSystem"), "{}", text(&app));
        assert!(root_named(&text(&app)), "{}", text(&app));
    }

    /// Whether a document's root SpaceSystem still has its name.
    ///
    /// # Arguments
    ///
    /// * `text` - The document.
    ///
    /// # Returns
    ///
    /// True if the first SpaceSystem start tag has a name attribute.
    fn root_named(text: &str) -> bool {
        let start = text.find("<SpaceSystem").expect("a root");
        let tag = &text[start..start + text[start..].find('>').unwrap()];
        tag.contains(" name=")
    }

    #[test]
    fn inserts_only_what_fits_and_makes_it_complete() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        select(&w, row(&w, "ParameterTypeSet"));
        let inserts: Vec<String> = w
            .get_inserts()
            .iter()
            .map(|c| c.title.to_string())
            .collect();
        assert!(
            inserts
                .iter()
                .any(|t| t.starts_with("IntegerParameterType")),
            "{inserts:?}"
        );
        assert!(
            !inserts.iter().any(|t| t.starts_with("Parameter ")),
            "{inserts:?}"
        );
        let before = rows(&w).len();
        let int = w
            .get_inserts()
            .iter()
            .find(|c| c.title.starts_with("IntegerParameterType"))
            .unwrap();
        w.invoke_insert(int.index);
        assert!(rows(&w).len() > before);
        assert!(w.get_problems_title().starts_with("Problems: 0 error"));
        // The template of a CCSDS header goes in a SpaceSystem.
        select(&w, row(&w, "SpaceSystem"));
        let t = w.get_templates().iter().next().expect("a template").index;
        w.invoke_insert_template(t);
        assert!(w.get_status().contains("done"), "{}", w.get_status());
        assert!(w.get_problems_title().starts_with("Problems: 0 error"));
    }

    #[test]
    fn what_is_put_in_takes_the_selection() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let set = row(&w, "ParameterTypeSet");
        select(&w, set);
        let int = w
            .get_inserts()
            .iter()
            .find(|c| c.title.starts_with("IntegerParameterType"))
            .unwrap();
        w.invoke_insert(int.index);
        let made: Vec<_> = w
            .get_rows()
            .iter()
            .filter(|r| r.selected || r.marked)
            .map(|r| (r.id, r.label.to_string(), r.selected, r.marked))
            .collect();
        assert_eq!(made.len(), 1, "{made:?}");
        assert!(made[0].1.starts_with("IntegerParameterType"), "{made:?}");
        assert!(made[0].2 && made[0].3, "{made:?}");
        assert_ne!(made[0].0, set);
        // The line and its handle are at the new element's depth.
        let depth = w
            .get_rows()
            .iter()
            .find(|r| r.marked)
            .map(|r| r.depth)
            .unwrap();
        assert_eq!(w.get_top_depth(), depth);
        // So is a new comment, put in before the selected element.
        w.invoke_add_comment();
        let marked: Vec<_> = w
            .get_rows()
            .iter()
            .filter(|r| r.selected || r.marked)
            .map(|r| (r.kind.to_string(), r.selected, r.marked))
            .collect();
        assert_eq!(marked, vec![("comment".to_string(), true, true)]);
    }

    #[test]
    fn the_selection_moves_with_its_mark_after_a_delete() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        let gone = row(&w, "FloatParameterType  PowerType");
        select(&w, gone);
        w.invoke_delete_selected();
        answer(&app, 0);
        let left: Vec<_> = w
            .get_rows()
            .iter()
            .filter(|r| r.selected || r.marked)
            .map(|r| (r.label.to_string(), r.selected, r.marked))
            .collect();
        assert_eq!(left.len(), 1, "{left:?}");
        assert!(left[0].1 && left[0].2, "{left:?}");
        assert!(!left[0].0.contains("PowerType"), "{left:?}");
        assert!(w.get_top_depth() >= 0);
    }

    #[test]
    fn a_problem_under_a_row_says_whether_it_is_a_warning() {
        let (app, dir) = editor(&[]);
        let from = format!(
            "{}/../examples/housekeeping/housekeeping.xtce",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(from)
            .unwrap()
            .replacen(
                "parameterTypeRef=\"PowerType\"",
                "parameterTypeRef=\"PowrType\"",
                1,
            )
            .replacen("coefficient=\"0.125\"", "coefficient=\"one eighth\"", 1);
        let path = dir.path().join("faulty.xtce");
        std::fs::write(&path, text).unwrap();
        open_path(&app, path, None);
        open_all(&app, 0);
        let w = win(&app, 0);
        let shown: Vec<_> = w
            .get_rows()
            .iter()
            .filter(|r| !r.problem.is_empty())
            .map(|r| (r.problem.to_string(), r.problem_severity.to_string()))
            .collect();
        let of = |text: &str| {
            shown
                .iter()
                .find(|(p, _)| p.contains(text))
                .unwrap_or_else(|| panic!("no {text}: {shown:?}"))
                .1
                .clone()
        };
        assert_eq!(of("PowrType"), "warning");
        assert_eq!(of("one eighth"), "error");
    }

    #[test]
    fn follows_a_reference_into_another_document() {
        let (app, _dir) = editor(&[
            "examples/split-mission/dt.xtce",
            "examples/split-mission/pus.xtce",
            "examples/split-mission/rover.xtce",
        ]);
        let rover = win(&app, 2);
        open_all(&app, 2);
        let p = rover
            .get_rows()
            .iter()
            .find(|r| r.label.starts_with("Parameter "))
            .expect("a parameter")
            .id;
        select(&rover, p);
        let wanted = rover
            .get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == p)
            .and_then(|r| r.attrs.iter().find(|a| a.name == "parameterTypeRef"))
            .map(|a| a.value.to_string())
            .unwrap();
        rover.invoke_follow(p, "parameterTypeRef".into());
        // The type is shown selected in the window of the document that
        // defines it, whose name is the reference's last part.
        let name = wanted.rsplit('/').next().unwrap().to_string();
        let a = app.borrow();
        let shown = a.wins.iter().any(|w| {
            w.window.get_rows().iter().any(|r| {
                r.selected
                    && r.kind == "element"
                    && r.label.ends_with(&format!("Type  {name}"))
            })
        });
        assert!(shown, "{wanted} was not shown");
    }

    #[test]
    fn opens_and_closes_the_selection_to_a_depth() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        assert_eq!(deepest(&w), 1);
        let root = row(&w, "SpaceSystem");
        select(&w, root);
        // Opening to 3 shows the elements three deep, and no deeper.
        w.invoke_depth_to(3, true);
        assert_eq!(deepest(&w), 3);
        // Closing a part of what is shown to 2 leaves the rest open.
        let tm = row(&w, "TelemetryMetaData");
        let tm_index = w
            .get_rows()
            .iter()
            .find(|r| r.kind == "element" && r.id == tm)
            .unwrap()
            .index;
        w.invoke_pick(tm_index, false, false);
        w.invoke_depth_to(2, false);
        let rows = w.get_rows();
        let under_tm: Vec<_> = rows
            .iter()
            .skip_while(|r| r.id != tm)
            .skip(1)
            .take_while(|r| r.depth > 1)
            .filter(|r| r.kind == "element")
            .collect();
        assert!(under_tm.iter().all(|r| r.depth == 2 && !r.open));
        assert!(
            rows.iter().any(|r| r.id == root && r.open),
            "what holds it stays open"
        );
        // Closing the root to 1 closes everything below it.
        select(&w, root);
        w.invoke_depth_to(1, false);
        assert_eq!(deepest(&w), 1);
    }

    #[test]
    fn selects_the_rows_dragged_across() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        select(&w, row(&w, "SpaceSystem"));
        w.invoke_depth_to(3, true);
        w.invoke_mark_range(3, 1, false);
        let marked: Vec<i32> = w
            .get_rows()
            .iter()
            .filter(|r| r.marked)
            .map(|r| r.index)
            .collect();
        assert_eq!(marked, vec![1, 2, 3]);
        assert_eq!((w.get_first_marked(), w.get_last_marked()), (1, 3));
        // With Ctrl, a second drag adds to the first.
        let last = w.get_rows().row_count() as i32 - 1;
        assert!(last > 3, "{last} rows");
        w.invoke_mark_range(last, last, true);
        assert_eq!(w.get_rows().iter().filter(|r| r.marked).count(), 4);
    }

    #[test]
    fn converts_and_undoes_the_conversion() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        w.invoke_convert("1.2".into());
        let dialog = app
            .borrow()
            .converting
            .as_ref()
            .unwrap()
            .dialog
            .clone_strong();
        assert!(
            dialog.get_summary().contains("can be made"),
            "{}",
            dialog.get_summary()
        );
        dialog.set_accept_loss(true);
        dialog.invoke_go();
        assert_eq!(w.get_version(), "1.2", "{}", w.get_status());
        w.invoke_undo();
        assert_eq!(w.get_version(), "1.3");
    }

    #[test]
    fn the_source_is_held_to_the_version_too() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        w.invoke_load_source();
        let text = w.get_source().to_string();
        assert!(text.contains("<!--") || text.contains("SpaceSystem"));
        let bad = text.replacen(
            "name=\"Housekeeping\"",
            "bogus=\"1\" name=\"Housekeeping\"",
            1,
        );
        w.invoke_apply_source(bad.into());
        assert!(w.get_status().contains("not taken"), "{}", w.get_status());
        let good = text.replacen("name=\"Housekeeping\"", "name=\"House\"", 1);
        w.invoke_apply_source(good.into());
        assert_eq!(w.get_status(), "The source was taken");
        let _ = app;
    }

    /// Presses and lets go of a key with Ctrl held, as the windowing
    /// system gives it.
    ///
    /// # Arguments
    ///
    /// * `w`   - The window.
    /// * `key` - The key, as the text it gives.
    fn ctrl_key(w: &DocWindow, key: &str) {
        use slint::platform::{Key, WindowEvent};
        let control: SharedString = Key::Control.into();
        let window = w.window();
        window.dispatch_event(WindowEvent::KeyPressed {
            text: control.clone(),
        });
        window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: control });
    }

    /// The labels of the rows selected in a window's outline.
    ///
    /// # Arguments
    ///
    /// * `w` - The window.
    ///
    /// # Returns
    ///
    /// The labels.
    fn selected(w: &DocWindow) -> Vec<String> {
        w.get_rows()
            .iter()
            .filter(|r| r.selected)
            .map(|r| r.label.to_string())
            .collect()
    }

    #[test]
    fn ctrl_c_copies_rows_but_not_from_a_text_field() {
        use slint::platform::{Key, WindowEvent};
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        open_all(&app, 0);
        select(&w, row(&w, "Parameter  HeaterOn"));
        // With no text field being edited, Ctrl+C is Edit > Copy's.
        ctrl_key(&w, "c");
        assert!(
            w.get_status().starts_with("Copied Parameter HeaterOn"),
            "{}",
            w.get_status()
        );
        app.borrow_mut().copied = None;
        w.set_status("".into());
        // In a field, it is the field's, for its text.  Tab goes from
        // the outline to its fields.
        let tab: SharedString = Key::Tab.into();
        for _ in 0..10 {
            if !w.get_text_keys() {
                break;
            }
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
            w.window()
                .dispatch_event(WindowEvent::KeyReleased { text: tab.clone() });
        }
        assert!(!w.get_text_keys(), "a field has the focus");
        ctrl_key(&w, "c");
        assert!(app.borrow().copied.is_none(), "{}", w.get_status());
        assert_eq!(w.get_status(), "");
    }

    #[test]
    fn exit_closes_every_window_asking_about_unsaved_changes() {
        let (app, _dir) = editor(&[
            "examples/housekeeping/housekeeping.xtce",
            "examples/split-mission/rover.xtce",
        ]);
        app.borrow_mut().autosave = false;
        let rover = win(&app, 1);
        open_all(&app, 1);
        select(&rover, row(&rover, "ParameterSet"));
        rover.invoke_add_comment();
        assert!(rover.get_dirty());
        let asked = app.borrow().asks.len();
        win(&app, 0).invoke_exit();
        // The saved document's window is closed; the other asks first,
        // as closing it would.
        assert_eq!(app.borrow().asks.len(), asked + 1);
        assert_eq!(app.borrow().wins.len(), 1);
        let q = answer(&app, 1);
        assert!(q.contains("not saved"), "{q}");
        assert!(app.borrow().wins.is_empty());
    }

    /// Readings on the command line that the parser would refuse stop the
    /// editor starting; kept ones it would refuse are said to be wrong,
    /// and how to correct them.
    #[test]
    fn readings_the_parser_refuses_are_said_to_be_wrong() {
        i_slint_backend_testing::init_no_event_loop();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings");
        let given = crate::cli::Opening {
            resolve_open: Some(vec!["name-scope:sideways".into()]),
            ..Default::default()
        };
        let e = start(&given, Some(file.clone())).err().unwrap();
        assert!(e.contains("no resolution 'sideways'"), "{e}");
        std::fs::write(&file, "resolve-open=name-scope:sideways\n").unwrap();
        let app = start(&crate::cli::Opening::default(), Some(file)).unwrap();
        let status = win(&app, 0).get_status().to_string();
        assert!(status.contains("Tools > Readings"), "{status}");
        assert!(status.contains("sideways"), "{status}");
    }

    /// Tools > Readings refuses what the parser would, saying why, and
    /// takes and keeps what it would, which the packet layout then uses.
    #[test]
    fn readings_are_set_in_their_dialog_and_kept() {
        let (app, dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        // With none, the boolean is refused, naming the flag.
        w.invoke_show_layout();
        assert!(
            w.get_status().contains("boolean-value:reject rejects it"),
            "{}",
            w.get_status()
        );
        w.invoke_show_readings();
        let d = app
            .borrow()
            .readings_dialog
            .as_ref()
            .unwrap()
            .clone_strong();
        assert_eq!(d.get_resolve_open(), "");
        d.set_resolve_open("calibrated-rounding:sideways".into());
        d.invoke_done(true);
        assert!(d.get_error().contains("sideways"), "{}", d.get_error());
        assert!(app.borrow().readings_dialog.is_some());
        assert!(app.borrow().readings.resolve_open.is_empty());
        // The readings housekeeping.xtce needs, as its Makefile gives
        // them.
        d.set_resolve_open(
            "calibrated-rounding:half-up\nboolean-value:boolean\n\
             unlisted-enum:runtime-error\nfloat-type-size:encoding-size\n"
                .into(),
        );
        d.invoke_done(true);
        assert!(app.borrow().readings_dialog.is_none());
        assert!(w.get_status().contains("4 readings"), "{}", w.get_status());
        let kept = settings::load(Some(&dir.path().join("settings")));
        assert_eq!(
            kept.readings.resolve_open,
            [
                "calibrated-rounding:half-up",
                "boolean-value:boolean",
                "unlisted-enum:runtime-error",
                "float-type-size:encoding-size"
            ]
        );
        w.invoke_show_layout();
        assert!(app.borrow().layouts.len() == 1, "{}", w.get_status());
    }

    #[test]
    fn open_recent_lists_what_was_opened_and_saved() {
        let (app, dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        let hk = dir.path().join("housekeeping.xtce");
        let hk = std::fs::canonicalize(hk).unwrap();
        let listed: Vec<String> =
            w.get_recent().iter().map(|p| p.to_string()).collect();
        assert_eq!(listed, vec![hk.display().to_string()]);
        // Kept in the settings, for the next run.
        let kept = settings::load(Some(&dir.path().join("settings")));
        assert_eq!(kept.recent, vec![hk.clone()]);
        // A file saved goes to the head of the list.
        let other = dir.path().join("rover.xtce");
        std::fs::copy(
            format!(
                "{}/../examples/split-mission/rover.xtce",
                env!("CARGO_MANIFEST_DIR")
            ),
            &other,
        )
        .unwrap();
        w.invoke_open_recent(other.display().to_string().into());
        let rover = win(&app, 1);
        rover.invoke_save();
        assert_eq!(app.borrow().recent.len(), 2);
        assert!(app.borrow().recent[0].ends_with("rover.xtce"));
        // One no longer there is said so and taken off.
        std::fs::remove_file(&hk).unwrap();
        w.invoke_open_recent(hk.display().to_string().into());
        assert!(
            w.get_status().contains("no longer there"),
            "{}",
            w.get_status()
        );
        assert_eq!(app.borrow().recent.len(), 1);
        assert_eq!(w.get_recent().row_count(), 1);
        w.invoke_clear_recent();
        assert_eq!(w.get_recent().row_count(), 0);
        let kept = settings::load(Some(&dir.path().join("settings")));
        assert!(kept.recent.is_empty());
    }

    #[test]
    fn find_selects_and_shows_each_name_in_turn() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        let asks = w.get_reveal_asks();
        w.invoke_find();
        let d = app.borrow().inputs.last().unwrap().clone_strong();
        d.invoke_done(true, "HEATER".into());
        // The first, from the top, opened to and scrolled to.
        assert_eq!(selected(&w), vec!["BooleanParameterType  HeaterOnType"]);
        assert!(w.get_reveal_asks() > asks);
        w.invoke_find_next();
        assert_eq!(selected(&w), vec!["Parameter  HeaterOn"]);
        w.invoke_find_next();
        assert_eq!(selected(&w), vec!["Parameter  HeaterPower"]);
        // After the last, round to the first.
        w.invoke_find_next();
        assert_eq!(selected(&w), vec!["BooleanParameterType  HeaterOnType"]);
        app.borrow_mut().finding = "nothing like it".into();
        w.invoke_find_next();
        assert!(w.get_status().starts_with("No element's name holds"));
        assert_eq!(selected(&w), vec!["BooleanParameterType  HeaterOnType"]);
    }

    #[test]
    fn expands_and_collapses_the_whole_outline() {
        let (app, _dir) = editor(&["examples/housekeeping/housekeeping.xtce"]);
        let w = win(&app, 0);
        let all = {
            let a = app.borrow();
            a.session.docs[0].doc.root().in_order().len()
        };
        w.invoke_expand_all();
        let shown = rows(&w).len();
        assert_eq!(shown, all, "every element is shown");
        assert!(w
            .get_rows()
            .iter()
            .all(|r| r.kind != "element" || r.open || !r.has_kids));
        select(&w, row(&w, "Parameter  HeaterOn"));
        w.invoke_collapse_all();
        // As a document opens: the root open, and nothing below it.
        assert_eq!(deepest(&w), 1);
        assert_eq!(selected(&w), vec!["TelemetryMetaData"]);
    }
}
