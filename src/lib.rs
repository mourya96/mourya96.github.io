// src/lib.rs
mod components;
mod generated;

use leptos::prelude::*;
use leptos_router::{
    components::{Router, Routes, Route},
    hooks::use_params_map,
    path,
};

use components::{
    navbar::Navbar,
    hero::Hero,
    about::About,
    projects::Projects,
    skills::Skills,
    blog::BlogList,
    post::PostPage,
    contact::Contact,
    footer::Footer,
};

#[component]
pub fn App() -> impl IntoView {
    leptos::task::spawn_local(async { init_mouse_tracking(); });

    view! {
        <Router>
            <div id="cursor"></div>
            
            // Dynamic Background Orbs
            <div class="orb-wrapper w1"><div class="bg-orb orb-1"></div></div>
            <div class="orb-wrapper w2"><div class="bg-orb orb-2"></div></div>
            <div class="orb-wrapper w3"><div class="bg-orb orb-3"></div></div>

            <div class="text-main overflow-x-hidden relative z-10" style="min-height: 100vh;">
                <Navbar />
                <main>
                    <Routes fallback=|| view! {
                        <div class="hero">
                            <p class="hero-title text-gradient">"404"</p>
                            <a href="/" class="btn-neon mt-8">"RETURN HOME"</a>
                        </div>
                    }>
                        <Route path=path!("/")     view=Home />
                        <Route path=path!("/blog") view=BlogList />
                        <Route path=path!("/blog/:slug") view=BlogPost />
                    </Routes>
                </main>
                <Footer />
            </div>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    view! {
        <Hero />
        <About />
        <Projects />
        <Skills />
        <Contact />
    }
}

#[component]
fn BlogPost() -> impl IntoView {
    let params = use_params_map();
    let slug   = move || params.with(|p| p.get("slug").unwrap_or_default());
    view! { <PostPage slug=slug() /> }
}

fn init_mouse_tracking() {
    use wasm_bindgen::prelude::*;
    
    let window = web_sys::window().unwrap();
    
    let cursor_cb = Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
        let win = web_sys::window().unwrap();
        let doc = win.document().unwrap();
        
        if let Some(cursor) = doc.get_element_by_id("cursor") {
            let el = cursor.unchecked_into::<web_sys::HtmlElement>();
            let _ = el.style().set_property("left", &format!("{}px", e.client_x()));
            let _ = el.style().set_property("top",  &format!("{}px", e.client_y()));
        }
        
        if let Some(root) = doc.document_element() {
            let html = root.unchecked_into::<web_sys::HtmlElement>();
            let x_pct = e.client_x() as f64 / win.inner_width().unwrap().as_f64().unwrap();
            let y_pct = e.client_y() as f64 / win.inner_height().unwrap().as_f64().unwrap();
            let _ = html.style().set_property("--mouse-x", &format!("{:.3}", x_pct));
            let _ = html.style().set_property("--mouse-y", &format!("{:.3}", y_pct));
        }
    });
    window.add_event_listener_with_callback("mousemove", cursor_cb.as_ref().unchecked_ref()).unwrap();
    cursor_cb.forget();

    let hover_cb = Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
        if let Some(cursor) = web_sys::window().unwrap().document().unwrap().get_element_by_id("cursor") {
            let el     = cursor.unchecked_into::<web_sys::HtmlElement>();
            let target = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
            let is_int = target.map(|t| {
                let tag = t.tag_name().to_lowercase();
                tag == "a" || tag == "button" || t.closest("[data-hover]").unwrap_or(None).is_some() || t.closest(".btn-neon").unwrap_or(None).is_some() || t.closest(".glass-card").unwrap_or(None).is_some()
            }).unwrap_or(false);
            if is_int { let _ = el.class_list().add_1("hovering"); }
            else       { let _ = el.class_list().remove_1("hovering"); }
        }
    });
    window.add_event_listener_with_callback("mouseover", hover_cb.as_ref().unchecked_ref()).unwrap();
    hover_cb.forget();
}
