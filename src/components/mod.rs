// One component per file. Modules are `pub` and pages import the component
// struct directly (e.g. `use crate::components::nav::nav`) — re-exporting the
// struct up to `components` would collide with the same-named module, since
// Rust modules and structs share one namespace.
pub mod card;
pub mod head;
pub mod hello;
pub mod nav;
pub mod styles;
