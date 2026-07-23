use topcoat::{Result, router::page, view::view};

use crate::components::{card::card, head::head, nav::nav};

#[page("/about")]
async fn about() -> Result {
    view! {
        <!DOCTYPE html>
        <html>
            head(title: "About")
            <body>
                nav(current: "/about")
                <main>
                    <h1>"About"</h1>
                    card(title: "What is this?", body: "A demo exercising pages, components, props and reactivity.")
                </main>
            </body>
        </html>
    }
}
