# Hello World

A simple learning project built with [Topcoat](https://github.com/tokio-rs/topcoat), a full-stack Rust web framework. This app demonstrates pages, components, props, and client-side reactivity using Topcoat's `view!` macro.

## What is this?

This is a small demo application created to explore how Topcoat works. It is not a production app. It covers the basics: rendering HTML on the server, passing data between components, and handling user interaction without a separate API layer.

The app has three pages:

- **Home** (`/`) - A welcome page with a greeting and a card component.
- **About** (`/about`) - A short description of the project.
- **Counter** (`/counter`) - An interactive counter that updates in the browser using Topcoat's signal-based reactivity.

## Project structure

```
src/
  main.rs              Application entry point
  pages/
    mod.rs             Page module declarations
    home.rs            Home page
    about.rs           About page
    counter.rs         Counter page (client reactivity demo)
  components/
    mod.rs             Component module declarations
    nav.rs             Site navigation with active link highlighting
    hello.rs           Greeting component
    card.rs            Titled content card
    head.rs            Shared document head with meta and styles
    styles.rs          Global CSS (dark theme)
```

## How it works

Topcoat uses a `view!` macro that looks like HTML but runs on the server. Components are async Rust functions decorated with `#[component]`. Pages are async functions decorated with `#[page("...")]` where the string is the URL path.

Routing is handled automatically. The router discovers all pages registered with `#[page]` and maps them to their URLs. No manual route configuration is needed.

The counter page shows Topcoat's client reactivity. A `signal` holds the count value, and `$(...)` expressions in the template re-run in the browser whenever the signal changes. This happens without a page reload or a server round-trip.

## Getting started

### Prerequisites

- Rust (edition 2024 or later)
- Cargo

### Run the app

```sh
cargo run
```

The server will start and serve the app. Visit the URL shown in the terminal output (typically `http://127.0.0.1:3000`).

### Formatting

Topcoat provides a CLI tool to format `view!` macro bodies:

```sh
cargo install topcoat-cli
topcoat fmt
```

## Key concepts demonstrated

- **Server-side rendering** - All HTML is generated on the server.
- **Components** - Reusable async functions that return HTML via `view!`.
- **Props** - Data passed to components as function arguments.
- **Client reactivity** - `signal` and `$(...)` expressions for browser-side updates.
- **Navigation** - A shared nav component with active link highlighting.
- **Inline styles** - A global stylesheet injected through the `head` component.

## Learn more

- [Topcoat documentation](https://github.com/tokio-rs/topcoat)
- [Topcoat on crates.io](https://crates.io/crates/topcoat)
- [Topcoat API docs](https://docs.rs/topcoat/latest/topcoat)

## License

This project is for learning purposes. Topcoat is licensed under the MIT license.
