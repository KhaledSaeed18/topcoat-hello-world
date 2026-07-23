/// Global stylesheet, injected inline by the [`head`](super::head) component.
///
/// Note: Topcoat HTML-escapes interpolated text, including this string inside
/// `<style>`, so the CSS deliberately avoids `<`, `>`, `&`, and `"`.
pub const STYLES: &str = "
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
