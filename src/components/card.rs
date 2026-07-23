use topcoat::{
    Result,
    view::{component, view},
};

/// A titled content card.
#[component]
pub async fn card(title: &str, body: &str) -> Result {
    view! {
        <section>
            <h2>(title)</h2>
            <p>(body)</p>
        </section>
    }
}
