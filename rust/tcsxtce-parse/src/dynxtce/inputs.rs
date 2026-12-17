//! The inputs of a custom algorithm, as the run-time codec gives them to
//! the function the application supplies: a view of the packet's values,
//! borrowed where they are held, so that giving them copies and
//! allocates nothing.

use crate::dynxtce::api::{typed_datum, Datum};
use crate::dynxtce::enum_label;
use crate::dynxtce::interp::{compared, eng_of_raw, reach, Look, Val};
use crate::model::{Encoding, HookInput, Input, Local, RawInput, VType};

/// The inputs of one call of a custom algorithm's function, in its
/// InputSet's order, each with its name: the `inputName`, else the name
/// of the parameter or argument it reads, else the Constant's
/// `constantName`. A Constant is given as text, as written.
///
/// Inputs may be used from any thread that has them; they borrow the
/// values of the packet being decoded or encoded, and live as long as
/// the call.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    /// The algorithm's inputs, as its hook names them.
    names: &'a [HookInput],
    /// This use's inputs, in the same order.
    inputs: &'a [Input],
    /// The values of the packet, which the inputs read; `None` for a
    /// stream's algorithm, whose inputs are all Constants.
    vals: Option<&'a dyn Look>,
}

impl std::fmt::Debug for Inputs<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut l = f.debug_map();
        for i in 0..self.len() {
            l.entry(&self.names[i].name, &self.view(i));
        }
        l.finish()
    }
}

impl<'a> Inputs<'a> {
    /// Makes the inputs of one call.
    ///
    /// # Arguments
    ///
    /// * `names`  - The algorithm's inputs, as its hook names them.
    /// * `inputs` - This use's inputs, in the same order.
    /// * `vals`   - The values of the packet.
    ///
    /// # Returns
    ///
    /// The inputs.
    pub(crate) fn new(
        names: &'a [HookInput],
        inputs: &'a [Input],
        vals: &'a dyn Look,
    ) -> Self {
        Inputs {
            names,
            inputs,
            vals: Some(vals),
        }
    }

    /// Makes the inputs of one call of a stream's algorithm, which are
    /// all Constants.
    ///
    /// # Arguments
    ///
    /// * `names`  - The algorithm's inputs, as the stream names them.
    /// * `inputs` - The Constants, in the same order.
    ///
    /// # Returns
    ///
    /// The inputs.
    pub(crate) fn constants(
        names: &'a [HookInput],
        inputs: &'a [Input],
    ) -> Self {
        Inputs {
            names,
            inputs,
            vals: None,
        }
    }

    /// Gives how many inputs there are.
    ///
    /// # Returns
    ///
    /// The number, absent ones included.
    pub fn len(&self) -> usize {
        self.inputs.len()
    }

    /// Says whether there are no inputs.
    ///
    /// # Returns
    ///
    /// Whether the InputSet is empty.
    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty()
    }

    /// Gives an input's name.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// The name, or `None` past the last input.
    pub fn name(&self, i: usize) -> Option<&'a str> {
        self.names.get(i).map(|n| n.name.as_str())
    }

    /// Gives the identifier generated code gives an input: its name in
    /// snake case, kept clear of every target language's reserved words
    /// and of the other inputs' identifiers. Python's functions are given
    /// each input as the keyword argument of this name.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// The identifier, or `None` past the last input.
    pub fn ident(&self, i: usize) -> Option<&'a str> {
        self.names.get(i).map(|n| n.ident.as_str())
    }

    /// Finds an input by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name, as [`Inputs::name`] gives it.
    ///
    /// # Returns
    ///
    /// Its place, or `None` if no input has that name.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n.name == name)
    }

    /// Gives a single value an input holds: a number, an enumeration's
    /// value, a boolean, a string, binary data or a time.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// The value; `None` if it is absent (as one with an IncludeCondition
    /// may be), is an array or aggregate (see [`Inputs::view`]), or is
    /// past the last input.
    pub fn get(&self, i: usize) -> Option<Datum<'a>> {
        self.view(i)?.datum()
    }

    /// Gives a single value an input holds, by the input's name, as
    /// [`Inputs::get`] does.
    ///
    /// # Arguments
    ///
    /// * `name` - The input's name.
    ///
    /// # Returns
    ///
    /// The value, or `None` as [`Inputs::get`] gives it or if no input
    /// has that name.
    pub fn named(&self, name: &str) -> Option<Datum<'a>> {
        self.get(self.index(name)?)
    }

    /// Gives a view of what an input holds, which reaches into an array's
    /// elements and an aggregate's members. A value a program set raw is
    /// seen as the engineering value decoding its bits would give, unless
    /// the input reads the raw value.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place, from 0.
    ///
    /// # Returns
    ///
    /// The view, or `None` if the input is absent or past the last one,
    /// or is a value set raw that no engineering value of its type gives,
    /// such as one a calibrated integer type can't hold, which packing
    /// refuses before the algorithm is called.
    pub fn view(&self, i: usize) -> Option<InputView<'a>> {
        match self.inputs.get(i)? {
            Input::Const(text) => Some(InputView {
                held: Held::Text(text),
            }),
            Input::Value(l, path, vt, raw) => {
                let vals = self.vals?;
                let l: &'a Local = l.get(vals.recs());
                let (v, t) = match raw {
                    Some(RawInput::Kept) => {
                        let v = vals.raw(l.id)?;
                        compared(v, l.vt(), vt, true, path).ok()?
                    }
                    _ => {
                        let v = vals.val(l.id)?;
                        let (v, t) = reach(v, l.vt(), path).ok()?;
                        // A raw value a program set is read as the
                        // engineering value decoding its bits would give,
                        // as everything else that reads it while packing
                        // reads it.
                        if let Some(e) = eng_of_raw(t, v, vals).ok()? {
                            return Some(InputView {
                                held: Held::Eng(eng_datum(&e, t)?, t),
                            });
                        }
                        (v, t)
                    }
                };
                let held = match (raw, v) {
                    (Some(RawInput::Text), Val::Bool(b)) => Held::Text(if *b {
                        &t.one_string
                    } else {
                        &t.zero_string
                    }),
                    (Some(RawInput::Bytes), Val::Str(s)) => {
                        Held::Bytes(s.as_bytes())
                    }
                    _ => Held::Val(v, t),
                };
                Some(InputView { held })
            }
        }
    }
}

/// Gives the datum of an engineering value made from a raw value, which
/// is a single number, enumeration value or boolean and so borrows
/// nothing.
///
/// # Arguments
///
/// * `v` - The engineering value, as [`eng_of_raw`] gives it.
/// * `t` - Its type, which says whether a float is a time.
///
/// # Returns
///
/// The datum, or `None` for a value of another kind, which
/// [`eng_of_raw`] doesn't give.
fn eng_datum(v: &Val, t: &VType) -> Option<Datum<'static>> {
    Some(match v {
        Val::Int(i) => Datum::Int(*i),
        Val::Float(x) if crate::dynxtce::time_kind(t).is_some() => {
            Datum::Time(*x)
        }
        Val::Float(x) => Datum::Float(*x),
        Val::Enum(i) => Datum::Enum(*i as i128),
        Val::Bool(b) => Datum::Bool(*b),
        _ => return None,
    })
}

/// What an [`InputView`] sees.
#[derive(Debug, Clone, Copy)]
enum Held<'a> {
    /// A value of the packet and its type.
    Val(&'a Val, &'a VType),
    /// The engineering value of a raw value a program set, which decoding
    /// its bits would give, and its type.
    Eng(Datum<'static>, &'a VType),
    /// Text: a Constant's, or a boolean's raw value held as text.
    Text(&'a str),
    /// The raw value of a string held as binary data.
    Bytes(&'a [u8]),
}

/// A view of what an input of a custom algorithm holds, or of an element
/// or member of it. It borrows the packet's values, as [`Inputs`] does.
#[derive(Debug, Clone, Copy)]
pub struct InputView<'a> {
    /// What it sees.
    held: Held<'a>,
}

impl<'a> InputView<'a> {
    /// Gives the single value it sees.
    ///
    /// # Returns
    ///
    /// The value, or `None` for an array or aggregate, whose elements and
    /// members [`InputView::element`] and [`InputView::member`] give.
    pub fn datum(&self) -> Option<Datum<'a>> {
        match self.held {
            Held::Text(s) => Some(Datum::Str(s)),
            Held::Bytes(b) => Some(Datum::Binary(b)),
            Held::Eng(d, _) => Some(d),
            Held::Val(Val::Agg(_) | Val::Arr(..), _) => None,
            Held::Val(v, t) => Some(typed_datum(v, t)),
        }
    }

    /// Gives the label of an enumeration's value.
    ///
    /// # Returns
    ///
    /// The label whose value, or range of values, holds it, or `None`
    /// if no label has the value or this is no enumeration's value.
    pub fn label(&self) -> Option<&'a str> {
        match self.held {
            Held::Val(v, t) if t.kind == "enum" => match typed_datum(v, t) {
                Datum::Enum(i) => enum_label(t, i),
                _ => None,
            },
            Held::Eng(Datum::Enum(i), t) if t.kind == "enum" => {
                enum_label(t, i)
            }
            _ => None,
        }
    }

    /// Gives how many elements an array has, or members an aggregate has.
    ///
    /// # Returns
    ///
    /// The number; 0 for a single value.
    pub fn len(&self) -> usize {
        match self.held {
            Held::Val(Val::Arr(_, used), _) => *used,
            Held::Val(Val::Agg(ms), _) => ms.len(),
            _ => 0,
        }
    }

    /// Says whether it is a single value, or an array or aggregate with
    /// nothing in it.
    ///
    /// # Returns
    ///
    /// Whether [`InputView::len`] is 0.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Gives an element of an array.
    ///
    /// # Arguments
    ///
    /// * `k` - The element's place, from 0, its elements in the order
    ///         they are encoded.
    ///
    /// # Returns
    ///
    /// The element, or `None` if this is no array or has no such
    /// element.
    pub fn element(&self, k: usize) -> Option<InputView<'a>> {
        let Held::Val(Val::Arr(all, used), t) = self.held else {
            return None;
        };
        let Encoding::Array(e) = &t.enc else {
            return None;
        };
        let v = all[..*used].get(k)?;
        Some(InputView {
            held: Held::Val(v, &e.elem),
        })
    }

    /// Gives a member of an aggregate, by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The member's name, as the aggregate's type gives it.
    ///
    /// # Returns
    ///
    /// The member, or `None` if this is no aggregate, has no such member,
    /// or the member is absent.
    pub fn member(&self, name: &str) -> Option<InputView<'a>> {
        let Held::Val(Val::Agg(ms), t) = self.held else {
            return None;
        };
        let Encoding::Aggregate(e) = &t.enc else {
            return None;
        };
        let k = e.members.iter().position(|m| m.name == name)?;
        Some(InputView {
            held: Held::Val(ms[k].held()?, &e.members[k].vtype),
        })
    }

    /// Gives an element of an array or a member of an aggregate, by its
    /// place.
    ///
    /// # Arguments
    ///
    /// * `k` - Its place, from 0: an array's elements in the order they
    ///         are encoded, an aggregate's members in its type's order.
    ///
    /// # Returns
    ///
    /// The element or member, or `None` if this is a single value, has
    /// no such element or member, or the member is absent.
    pub fn child(&self, k: usize) -> Option<InputView<'a>> {
        match self.held {
            Held::Val(Val::Arr(..), _) => self.element(k),
            Held::Val(Val::Agg(_), _) => self.member(self.member_name(k)?),
            _ => None,
        }
    }

    /// Gives the name of an aggregate's member.
    ///
    /// # Arguments
    ///
    /// * `k` - The member's place, from 0.
    ///
    /// # Returns
    ///
    /// The name, or `None` if this is no aggregate or has no such member.
    pub fn member_name(&self, k: usize) -> Option<&'a str> {
        let Held::Val(Val::Agg(_), t) = self.held else {
            return None;
        };
        let Encoding::Aggregate(e) = &t.enc else {
            return None;
        };
        e.members.get(k).map(|m| m.name.as_str())
    }
}
