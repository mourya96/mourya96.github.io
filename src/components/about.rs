use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    view! {
        <section id="about" class="container section-py animate-fade-in delay-100">

            // Section label
            <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 4rem;">
                <span class="font-ui" style="color: var(--neon-cyan);">"01 //"</span>
                <h2 class="font-display" style="font-size: 4rem; color: var(--text-main);">"ABOUT"</h2>
                <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
            </div>

            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 4rem; align-items: start;">

                // Left: text
                <div style="display: flex; flex-direction: column; gap: 1.5rem;">
                    <p class="prose">
                        "I am a Data Science student pursuing my MS at IIIT Hyderabad (CGPA: 9.5), having previously completed my BS in Data Science from IIT Madras and BTech in Electrical Engineering from IIT Roorkee."
                    </p>
                    <p class="prose">
                        "I have gained hands-on experience as an AI/ML Intern at BYOL Academy, where I built a DeBERTa-based AI Content Detector with a dual-level ensemble scoring architecture, and as a Data Science Intern at GAVS Technologies, developing gesture recognition pipelines and WebRTC applications."
                    </p>
                    <p class="prose">
                        "My current focus is on agentic AI, building scalable database backends with natural language interfaces, and fine-tuning language and speech models. And yes, I still consider debugging Linux system services a form of weekend entertainment."
                    </p>

                    // Tags row
                    <div style="display: flex; flex-wrap: wrap; gap: 0.8rem; margin-top: 1rem;">
                        {["Open to Roles", "ML Research", "Systems Engineering", "India"].iter().map(|t| view! {
                            <span class="font-ui" style="font-size: 0.75rem; border: 1px solid var(--border-color); padding: 0.5rem 1rem; transition: all 0.3s;" onmouseover="this.style.borderColor='var(--neon-magenta)'; this.style.color='var(--neon-magenta)'" onmouseout="this.style.borderColor='var(--border-color)'; this.style.color=''">
                                {*t}
                            </span>
                        }).collect_view()}
                    </div>
                </div>

                // Right: info card
                <div>
                    <div class="glass-card" style="padding: 2rem;">
                        <div style="height: 3px; width: 100%; background: linear-gradient(90deg, var(--neon-cyan), var(--neon-purple)); margin-bottom: 2rem;"></div>

                        <div class="font-ui" style="color: var(--neon-magenta); margin-bottom: 1.5rem;">
                            "SYSTEM SPECS"
                        </div>

                        {[
                            ("OS",       "Arch Linux"),
                            ("EDU",      "IIIT-H / IIT-M / IIT-R"),
                            ("FOCUS",    "Agentic AI & ML"),
                            ("STACK",    "Python · Rust · FastAPI"),
                            ("MODELS",   "vLLM · Qwen · Whisper"),
                            ("STATUS",   "Available for Hire"),
                        ].iter().enumerate().map(|(i, (k, v))| view! {
                            <div style=format!("display: flex; justify-content: space-between; align-items: baseline; padding: 1rem 0; border-bottom: 1px solid var(--border-color); {}", if i == 0 { "border-top: 1px solid var(--border-color);" } else { "" })>
                                <span class="font-ui" style="color: var(--text-muted); font-size: 0.75rem;">{*k}</span>
                                <span style="font-family: 'Fira Code', monospace; font-size: 0.85rem; color: var(--text-main); text-align: right;">{*v}</span>
                            </div>
                        }).collect_view()}

                        <div style="margin-top: 1.5rem; display: flex; align-items: center; gap: 0.5rem;">
                            <span style="width: 8px; height: 8px; border-radius: 50%; background: var(--neon-green); box-shadow: 0 0 8px var(--neon-green);"></span>
                            <span class="font-ui" style="color: var(--neon-green); font-size: 0.75rem;">"System online"</span>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
