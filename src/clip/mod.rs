// The system clipboard for files, backend half: a std-only Wayland data-control client.
pub mod cli;
pub mod control;
mod end;
pub mod format;
pub mod own;
pub mod owner;
pub(crate) mod protocol;
mod receive;
pub mod reply;
pub mod watch;
pub mod wire;

#[cfg(test)]
pub(crate) mod testutil;
