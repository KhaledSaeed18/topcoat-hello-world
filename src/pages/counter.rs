use topcoat::{Result, router::page, view::view};

use crate::components::{head::head, nav::nav};

#[page("/counter")]
async fn counter() -> Result {
    view! {
        <!DOCTYPE html>
        <html>
            head(title: "Counter")
            <body>
                nav(current: "/counter")
                <main>
                    signal count = 0.0;

                    <h1>"Counter"</h1>
                    <div class="counter">
                        <button @click=$(|_e| count.set(count.get() - 1.0))>"-"</button>
                        <span>$(count.get())</span>
                        <button @click=$(|_e| count.set(count.get() + 1.0))>"+"</button>
                    </div>
                </main>
            </body>
        </html>
    }
}
