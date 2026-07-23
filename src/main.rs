use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt, page},
    view::{component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(
        Router::builder()
            .discover()
            .assets(AssetBundle::load().unwrap())
            .build(),
    )
    .await
    .unwrap();
}

const STYLES: &str = "
    :root {
        --bg: #0f172a;
        --fg: #e2e8f0;
        --muted: #94a3b8;
        --accent: #6366f1;
        --card: #1e293b;
        --border: #334155;
    }
    * { box-sizing: border-box; }
    body {
        margin: 0;
        font-family: system-ui, sans-serif;
        background: var(--bg);
        color: var(--fg);
        line-height: 1.6;
    }
    nav {
        display: flex;
        gap: 0.5rem;
        padding: 1rem 1.5rem;
        background: var(--card);
        border-bottom: 1px solid var(--border);
    }
    nav a {
        color: var(--fg);
        text-decoration: none;
        padding: 0.4rem 0.85rem;
        border-radius: 0.5rem;
        font-weight: 500;
    }
    nav a:hover { background: var(--border); }
    nav a[aria-current=page] { background: var(--accent); color: white; }
    main { max-width: 640px; margin: 0 auto; padding: 2rem 1.5rem; }
    h1 { font-size: 2rem; margin-top: 0; }
    p { color: var(--muted); }
    section {
        background: var(--card);
        border: 1px solid var(--border);
        border-radius: 0.75rem;
        padding: 1rem 1.25rem;
        margin: 1.5rem 0;
    }
    section h2 { margin-top: 0; font-size: 1.15rem; }
    .counter {
        display: flex;
        align-items: center;
        gap: 1.25rem;
        font-size: 2rem;
        font-variant-numeric: tabular-nums;
    }
    button {
        font-size: 1.25rem;
        width: 2.75rem;
        height: 2.75rem;
        border: none;
        border-radius: 0.6rem;
        background: var(--accent);
        color: white;
        cursor: pointer;
    }
    button:hover { filter: brightness(1.12); }
";

#[component]
async fn head(title: &str) -> Result {
    view! {
        <head>
            <meta charset="utf-8" />
            <meta name="viewport" content="width=device-width, initial-scale=1" />
            <title>(title)</title>
            topcoat::runtime::script()
            topcoat::dev::script()
            <style>(STYLES)</style>
        </head>
    }
}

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

#[component]
async fn hello(name: &str) -> Result {
    view! {
        <h1>"Hello, " (name) "!"</h1>
    }
}

#[component]
async fn nav(current: &str) -> Result {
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

#[component]
async fn card(title: &str, body: &str) -> Result {
    view! {
        <section>
            <h2>(title)</h2>
            <p>(body)</p>
        </section>
    }
}
