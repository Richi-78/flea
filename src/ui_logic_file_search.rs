//! Search's front-end logic shared by the window and the TUI: the live session, its wire and its words.
mod contents;
mod matching;
mod session;
mod text;
mod types;
mod wire;

pub use contents::{contents_hex, ContentsMatch, ContentsMatches};
pub use matching::{base, clean_paste, is_printable, location, run, tilde};
pub use session::Session;
pub use text::{frame_kind, note, nothing_matches, scope_label, status_line, way_out, Frame};
pub use types::{Effect, Key, Kind, ListingState, Mode, Pane, Scope, Stamps};
pub use wire::{parse_line, Line, Request, Wire};

#[cfg(test)]
mod contents_tests;
#[cfg(test)]
mod matching_tests;
#[cfg(test)]
mod session_more_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod wire_tests;
