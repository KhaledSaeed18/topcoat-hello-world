use topcoat::{
    Result,
    view::{component, view},
};

/// Site navigation. `current` is the active path, highlighted via
/// `aria-current="page"`.
#[component]
pub async fn nav(current: &str) -> Result {
    let items = [("/", "Home"), ("/about", "About"), ("/counter", "Counter")];
    view! {
        <nav>
            for (url, label) in items {
                <a
                    href=(url)
                    if url == current {
                        aria-current="page"
                    }
                >
                    (label)
                </a>
            }
        </nav>
    }
}
