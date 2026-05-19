use leptos::prelude::*;

#[component]
pub fn Contact() -> impl IntoView {
    view! {
        <section id="contact" class="container section-py animate-fade-in delay-100">
            <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 4rem;">
                <span class="font-ui" style="color: var(--neon-magenta);">"04 //"</span>
                <h2 class="font-display" style="font-size: 4rem; color: var(--text-main);">"CONTACT"</h2>
                <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
            </div>

            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 4rem; align-items: start;">
                // Left: CTA block
                <div style="display: flex; flex-direction: column; gap: 2rem;">
                    <p class="font-display" style="font-size: clamp(3rem, 5vw, 5rem); line-height: 1.1; color: var(--text-main);">
                        "LET'S BUILD"
                        <br/>
                        <span style="color: var(--neon-cyan);">"SOMETHING"</span>
                        <br/>
                        "TOGETHER."
                    </p>
                    <p class="prose" style="max-width: 400px;">
                        "Open to AI/ML engineer roles, research positions, and any problem that sits at the intersection of ML and systems. If it's interesting, I'm in."
                    </p>

                    // Contact links
                    <div style="display: flex; flex-direction: column; gap: 1rem; margin-top: 1rem;">
                        {[
                            (r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"></path><polyline points="22,6 12,13 2,6"></polyline></svg>"#, "EMAIL",    "mourya.chakradhar.nagesh@gmail.com", "mailto:mourya.chakradhar.nagesh@gmail.com"),
                            (r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 19c-5 1.5-5-2.5-7-3m14 6v-3.87a3.37 3.37 0 0 0-.94-2.61c3.14-.35 6.44-1.54 6.44-7A5.44 5.44 0 0 0 20 4.77 5.07 5.07 0 0 0 19.91 1S18.73.65 16 2.48a13.38 13.38 0 0 0-7 0C6.27.65 5.09 1 5.09 1A5.07 5.07 0 0 0 5 4.77a5.44 5.44 0 0 0-1.5 3.78c0 5.42 3.3 6.61 6.44 7A3.37 3.37 0 0 0 9 18.13V22"></path></svg>"#, "GITHUB",   "github.com/mourya96", "https://github.com/mourya96"),
                            (r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6z"></path><rect x="2" y="9" width="4" height="12"></rect><circle cx="4" cy="4" r="2"></circle></svg>"#, "LINKEDIN", "linkedin.com/in/mourya-chakradhar-nagesh-andiboyina-a1627923a/", "https://linkedin.com/in/mourya-chakradhar-nagesh-andiboyina-a1627923a/"),
                        ].iter().map(|(icon, label, display, href)| view! {
                            <a href=*href target="_blank" style="display: flex; align-items: center; gap: 1.5rem; text-decoration: none;" onmouseover="this.querySelector('.c-disp').style.color='var(--neon-magenta)'" onmouseout="this.querySelector('.c-disp').style.color='var(--text-muted)'">
                                <span style="color: var(--neon-cyan); display: flex; align-items: center;" inner_html=*icon></span>
                                <div>
                                    <div class="font-ui" style="color: var(--text-main); font-size: 0.75rem; letter-spacing: 0.2em; margin-bottom: 0.2rem;">{*label}</div>
                                    <div class="c-disp" style="font-family: 'Inter', sans-serif; font-size: 0.9rem; color: var(--text-muted); transition: color 0.3s;">{*display}</div>
                                </div>
                            </a>
                        }).collect_view()}
                    </div>
                </div>

                // Right: form
                <div class="glass-card" style="padding: 2.5rem;">
                    <div style="display: flex; flex-direction: column; gap: 1.5rem;">
                        <div class="input-group">
                            <label class="font-ui" style="font-size: 0.75rem; color: var(--text-main); display: block; margin-bottom: 0.5rem;">"YOUR NAME"</label>
                            <input type="text" placeholder="Name" />
                        </div>
                        <div class="input-group">
                            <label class="font-ui" style="font-size: 0.75rem; color: var(--text-main); display: block; margin-bottom: 0.5rem;">"EMAIL"</label>
                            <input type="email" placeholder="your@email.com" />
                        </div>
                        <div class="input-group">
                            <label class="font-ui" style="font-size: 0.75rem; color: var(--text-main); display: block; margin-bottom: 0.5rem;">"MESSAGE"</label>
                            <textarea rows="4" placeholder="What are you building?" style="resize: none;"></textarea>
                        </div>
                    </div>

                    <button class="btn-neon" style="margin-top: 1.5rem; width: 100%; cursor: none;">
                        "SEND MESSAGE →"
                    </button>

                    <p class="font-ui" style="font-size: 0.75rem; color: var(--text-muted); text-transform: none; letter-spacing: 0.05em; margin-top: 1.5rem; text-align: center;">
                        "Or connect directly via email — I respond within 24 hours."
                    </p>
                </div>
            </div>
        </section>
    }
}
