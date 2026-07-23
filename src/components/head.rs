use topcoat::{
    Result,
    view::{component, view},
};

use crate::components::styles::STYLES;

/// Shared document `<head>`: metadata, the runtime + dev scripts, and the
/// inline global stylesheet. Every page renders this so interactive pages
/// always get [`topcoat::runtime::script`].
#[component]
pub async fn head(title: &str) -> Result {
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
