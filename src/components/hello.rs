use topcoat::{
    Result,
    view::{component, view},
};

/// Greets `name` in an `<h1>`.
#[component]
pub async fn hello(name: &str) -> Result {
    view! {
        <h1>"Hello, " (name) "!"</h1>
    }
}
