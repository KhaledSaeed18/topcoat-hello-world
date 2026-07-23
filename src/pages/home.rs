use topcoat::{Result, router::page, view::view};

use crate::components::{card::card, head::head, hello::hello, nav::nav};

#[page("/")]
async fn home() -> Result {
    view! {
        <!DOCTYPE html>
        <html>
            head(title: "Hello world")
            <body>
                nav(current: "/")
                <main>
                    hello(name: "World")
                    <p>"Welcome to a little Topcoat test app."</p>
                    card(title: "Pages", body: "Visit About and Counter using the nav above.")
                </main>
            </body>
        </html>
    }
}
