use leptos::prelude::*;

#[component]
pub fn Skills() -> impl IntoView {
    let row1_skills = vec![
        ("Python", "devicon-python-plain"), 
        ("Rust", "devicon-rust-plain"), 
        ("Java", "devicon-java-plain"), 
        ("C++", "devicon-cplusplus-plain"), 
        ("PyTorch", "devicon-pytorch-original"), 
        ("TensorFlow", "devicon-tensorflow-original"), 
        ("HuggingFace", "huggingface-svg"), 
        ("NumPy", "devicon-numpy-plain"),
        ("FastAPI", "devicon-fastapi-plain"), 
        ("Flask", "devicon-flask-original"), 
        ("VueJS", "devicon-vuejs-plain"), 
    ];

    let row2_skills = vec![
        ("SocketIO", "devicon-socketio-original"),
        ("PostgreSQL", "devicon-postgresql-plain"), 
        ("SQLite", "devicon-sqlite-plain"), 
        ("AWS", "devicon-amazonwebservices-plain-wordmark"), 
        ("GCP", "devicon-googlecloud-plain"), 
        ("Docker", "devicon-docker-plain"), 
        ("Git", "devicon-git-plain"), 
        ("GitHub", "devicon-github-original"),
        ("Linux", "devicon-linux-plain"),
        ("R", "devicon-r-plain"), 
        ("Bash", "devicon-bash-plain"),
    ];

    let dup_row1 = [row1_skills.clone(), row1_skills].concat();
    let dup_row2 = [row2_skills.clone(), row2_skills].concat();

    view! {
        <section id="skills" class="section-py animate-fade-in delay-100">
            <div class="container" style="display: flex; align-items: center; gap: 1rem; margin-bottom: 2rem;">
                <span class="font-ui" style="color: var(--neon-cyan);">"03 //"</span>
                <h2 class="font-display" style="font-size: 4rem; color: var(--text-main);">"SKILLS"</h2>
                <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
            </div>

            <div style="display: flex; flex-direction: column; gap: 2rem;">
                <div class="skills-ticker-wrap">
                    <div class="skills-ticker-inner">
                        {dup_row1.into_iter().map(|(item, icon_class)| view! {
                            <div class="skill-icon-item">
                                {if icon_class == "huggingface-svg" {
                                    view! { <img src="https://huggingface.co/front/assets/huggingface_logo-noborder.svg" style="width: 3.5rem; height: 3.5rem; filter: drop-shadow(0 0 8px rgba(255,255,255,0.3));" /> }.into_any()
                                } else if !icon_class.is_empty() {
                                    view! { <i class=icon_class></i> }.into_any()
                                } else {
                                    view! {
                                        <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"></path>
                                            <polyline points="22 4 12 14.01 9 11.01"></polyline>
                                        </svg>
                                    }.into_any()
                                }}
                                <span>{item}</span>
                            </div>
                        }).collect_view()}
                    </div>
                </div>

                <div class="skills-ticker-wrap">
                    <div class="skills-ticker-inner reverse">
                        {dup_row2.into_iter().map(|(item, icon_class)| view! {
                            <div class="skill-icon-item">
                                {if icon_class == "huggingface-svg" {
                                    view! { <img src="https://huggingface.co/front/assets/huggingface_logo-noborder.svg" style="width: 3.5rem; height: 3.5rem; filter: drop-shadow(0 0 8px rgba(255,255,255,0.3));" /> }.into_any()
                                } else if !icon_class.is_empty() {
                                    view! { <i class=icon_class></i> }.into_any()
                                } else {
                                    view! {
                                        <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"></path>
                                            <polyline points="22 4 12 14.01 9 11.01"></polyline>
                                        </svg>
                                    }.into_any()
                                }}
                                <span>{item}</span>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
