use dioxus::prelude::*;

const API_URL: &str = "http://127.0.0.1:3000/";

async fn fetch_hello() -> Result<String, reqwest::Error> {
    reqwest::get(API_URL)
        .await?
        .error_for_status()?
        .text()
        .await
}

#[component]
pub fn App() -> Element {
    let mut response = use_resource(fetch_hello);

    rsx! {
        h1 { "WiseWorkplace" }
        match &*response.read() {
            Some(Ok(message)) => rsx! {
                p { "{message}" }
            },
            Some(Err(error)) => rsx! {
                p { "Request failed: {error}" }
            },
            None => rsx! {
                p { "Loading..." }
            },
        }
        button { onclick: move |_| response.restart(), "Reload" }
    }
}