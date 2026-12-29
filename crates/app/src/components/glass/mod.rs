//! The glass over the main window. It moves the bleed clock and shows what
//! the master throws when it clips.

mod component;
#[cfg(test)]
mod tests;
mod types;

pub(crate) use types::Glass;
