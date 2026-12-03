//! Lays out the C and Python that the tcs-xtce parser and the binding
//! generator write, as the project's style asks: a port of the Python
//! `tcs_xtce.binding.wrap` and `tcs_xtce.binding.pyalign`, giving the same
//! bytes.

// Shared between threads by ownership alone.
#![forbid(unsafe_code)]
