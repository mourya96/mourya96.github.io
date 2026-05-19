use leptos::prelude::*;
use wasm_bindgen::prelude::*;

fn set_timeout(f: impl FnOnce() + 'static, millis: i32) {
    let cb = Closure::once(Box::new(f) as Box<dyn FnOnce()>);
    let _ = web_sys::window().unwrap().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), millis);
    cb.forget();
}

#[component]
pub fn Hero() -> impl IntoView {
    let (text_index, set_text_index) = signal(0);
    let full_text = "print(\"Hi! I am Mourya\")";
    let text_len = full_text.chars().count();
    
    // Typewriter effect
    Effect::new(move |_| {
        let current_index = text_index.get();
        if current_index < text_len {
            set_timeout(
                move || {
                    set_text_index.update(|i| *i += 1);
                },
                80,
            );
        }
    });

    view! {
        <section id="hero" class="hero section-py animate-fade-in" style="max-width: 1400px; margin: 0 auto; padding: 0 4rem;">
            <div class="relative z-10" style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8rem;">
                // Left Column: Profile Image
                <div class="delay-300 animate-fade-in" style="flex-shrink: 0; display: flex; justify-content: center; align-items: center;">
                    <div style="width: 450px; height: 450px; border-radius: 50%; overflow: hidden; border: 3px solid var(--neon-magenta); box-shadow: 0 0 30px rgba(255, 0, 60, 0.2);">
                        <img src="static/profile.jpg" alt="Profile" style="width: 100%; height: 100%; object-fit: cover; background: var(--bg-surface);" onerror="this.style.opacity='0'" />
                    </div>
                </div>

                // Right Column: Text & Content
                <div style="flex: 0 1 650px; min-width: 350px;">
                    // Main headline (Increased font size)
                    <div class="hero-title" style="font-family: 'Fira Code', monospace; color: var(--neon-cyan); font-size: clamp(1.8rem, 3vw, 2.8rem); font-weight: normal; text-transform: none; margin-bottom: 0;">
                        <div>
                            <span>{move || full_text.chars().take(text_index.get()).collect::<String>()}</span>
                            {move || if text_index.get() < text_len {
                                view! { <span class="typing-cursor"></span> }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}
                        </div>
                    </div>

                    // Bio (Slightly reduced font size)
                    <p class="hero-subtitle delay-200 animate-fade-in" style="margin-top: 1.5rem; font-size: 1.35rem; color: var(--text-main); font-family: 'Outfit', sans-serif; line-height: 1.5; max-width: 700px;">
                        "MS Data Science @ IIIT Hyderabad | Ex-Data Science Intern @ GAVS Technologies. Building intelligent agentic search, scalable DB backends, and fine-tuning ML models."
                    </p>

                // CTAs and Social Icons
                <div class="delay-300 animate-fade-in" style="display: flex; align-items: center; gap: 1.5rem; margin-top: 2rem;">
                    <a href="#projects" class="btn-neon">"SEE WORK →"</a>
                    <a href="#contact" class="btn-neon">"CONTACT"</a>
                    
                    <div style="display: flex; gap: 1rem; margin-left: 1rem;">
                        <a href="https://github.com/mourya96" target="_blank" style="color: var(--text-main); transition: color 0.3s;" onmouseover="this.style.color='var(--neon-purple)'" onmouseout="this.style.color='var(--text-main)'">
                            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 19c-5 1.5-5-2.5-7-3m14 6v-3.87a3.37 3.37 0 0 0-.94-2.61c3.14-.35 6.44-1.54 6.44-7A5.44 5.44 0 0 0 20 4.77 5.07 5.07 0 0 0 19.91 1S18.73.65 16 2.48a13.38 13.38 0 0 0-7 0C6.27.65 5.09 1 5.09 1A5.07 5.07 0 0 0 5 4.77a5.44 5.44 0 0 0-1.5 3.78c0 5.42 3.3 6.61 6.44 7A3.37 3.37 0 0 0 9 18.13V22"></path></svg>
                        </a>
                        <a href="mailto:mourya.chakradhar.nagesh@gmail.com" style="color: var(--text-main); transition: color 0.3s;" onmouseover="this.style.color='var(--neon-cyan)'" onmouseout="this.style.color='var(--text-main)'">
                            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"></path><polyline points="22,6 12,13 2,6"></polyline></svg>
                        </a>
                        <a href="https://www.linkedin.com/in/mourya-chakradhar-nagesh-andiboyina-a1627923a/" target="_blank" style="color: var(--text-main); transition: color 0.3s;" onmouseover="this.style.color='var(--neon-green)'" onmouseout="this.style.color='var(--text-main)'">
                            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6z"></path><rect x="2" y="9" width="4" height="12"></rect><circle cx="4" cy="4" r="2"></circle></svg>
                        </a>
                    </div>
                </div>

                    // Bottom stats row
                    <div class="hero-stats delay-400 animate-fade-in">
                        {[
                            ("9.5", "CGPA", "IIIT Hyderabad"),
                            // ("2+", "YEARS", "ML & Data Science"),
                            ("1", "PUBLICATION", "Conference Paper"),
                            ("3", "DEGREES", "IIIT-H, IIT-M, IIT-R"),
                        ].iter().map(|(num, label, sub)| view! {
                            <div>
                                <div class="stat-num" style="font-size: 2.5rem;">{*num}</div>
                                <div class="stat-label">{*label}</div>
                                <div style="font-size: 0.75rem; color: var(--text-muted); margin-top: 0.2rem;">{*sub}</div>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
