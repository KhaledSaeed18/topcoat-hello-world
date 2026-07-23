// Each module holds one `#[page]`. Declaring them here compiles their code so
// the `inventory` registrations run and `Router::discover()` finds the routes.
// Unlike Next.js, the URL comes from the `#[page("...")]` attribute, not the
// file path.
mod about;
mod counter;
mod home;
