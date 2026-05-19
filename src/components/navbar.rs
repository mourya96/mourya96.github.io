use leptos::prelude::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let (open, set_open) = signal(false);
    let (is_light, set_is_light) = signal(false);

    let toggle_theme = move |_| {
        set_is_light.update(|v| *v = !*v);
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(body) = document.body() {
                    let class_list = body.class_list();
                    if is_light.get() {
                        let _ = class_list.add_1("light-mode");
                    } else {
                        let _ = class_list.remove_1("light-mode");
                    }
                }
            }
        }
    };

    view! {
        <header class="navbar">
            <nav class="container">
                // Logo
                <a href="/" class="nav-brand" onmouseover="this.style.color='var(--neon-magenta)'" onmouseout="this.style.color='var(--text-main)'">
                    "MOURYA"
                </a>

                // Desktop links
                <div style="display: flex; align-items: center; gap: 2.5rem;" class="desktop-nav">
                    {[("ABOUT", "/#about"), ("PROJECTS", "/#projects"), ("SKILLS", "/#skills"), ("BLOG", "/blog"), ("CONTACT", "/#contact")]
                        .iter().map(|(label, href)| view! {
                            <a href=*href class="nav-link">
                                {*label}
                            </a>
                        }).collect_view()
                    }
                    <button
                        on:click=toggle_theme
                        class="btn-neon"
                        style="padding: 0.5rem; display: flex; align-items: center; justify-content: center; width: 40px; height: 40px; border-radius: 50%; cursor: none;"
                    >
                        {move || if is_light.get() {
                            view! {
                                <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    <circle cx="12" cy="12" r="5"></circle>
                                    <line x1="12" y1="1" x2="12" y2="3"></line>
                                    <line x1="12" y1="21" x2="12" y2="23"></line>
                                    <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line>
                                    <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line>
                                    <line x1="1" y1="12" x2="3" y2="12"></line>
                                    <line x1="21" y1="12" x2="23" y2="12"></line>
                                    <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line>
                                    <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>
                                </svg>
                            }.into_any()
                        } else {
                            view! {
                                <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
                                </svg>
                            }.into_any()
                        }}
                    </button>
                    <a href="/#contact" class="btn-neon" style="padding: 0.5rem 1.5rem; font-size: 0.8rem;">
                        "HIRE ME"
                    </a>
                </div>

                // Mobile hamburger
                <button
                    style="display: none; background: transparent; border: none; color: var(--text-main); cursor: none;"
                    class="mobile-toggle font-ui"
                    on:click=move |_| set_open.update(|v| *v = !*v)
                >
                    {move || if open.get() { "CLOSE" } else { "MENU" }}
                </button>
            </nav>

            // Mobile menu (Inline styling hack for simplicity)
            <style>
                "@media (max-width: 768px) { .desktop-nav { display: none !important; } .mobile-toggle { display: block !important; } }"
            </style>
            
            {move || open.get().then(|| view! {
                <div style="background: var(--bg-surface); padding: 2rem; display: flex; flex-direction: column; gap: 1.5rem; border-top: 1px solid var(--border-color);">
                    {[("ABOUT", "/#about"), ("PROJECTS", "/#projects"), ("SKILLS", "/#skills"), ("BLOG", "/blog"), ("CONTACT", "/#contact")]
                        .iter().map(|(label, href)| view! {
                            <a href=*href
                               class="font-display"
                               style="font-size: 2.5rem; color: var(--text-main); text-decoration: none;"
                               on:click=move |_| set_open.set(false)>
                                {*label}
                            </a>
                        }).collect_view()
                    }
                </div>
            })}
        </header>
    }
}
