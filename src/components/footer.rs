use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div style="height: 3px; background: linear-gradient(90deg, var(--neon-cyan), var(--neon-magenta), var(--neon-purple)); margin-bottom: 4rem;"></div>
            <div class="container" style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 2rem;">
                <span class="font-display" style="font-size: 2rem; color: var(--text-main); transition: color 0.3s;" onmouseover="this.style.color='var(--neon-cyan)'" onmouseout="this.style.color='var(--text-main)'">
                    "MOURYA"
                </span>
                <span class="font-ui" style="color: var(--text-muted); font-size: 0.75rem;">
                    "BUILT WITH LEPTOS · RUST · VANILLA CSS · WASM"
                </span>
                <div style="display: flex; align-items: center; gap: 0.5rem;">
                    <span style="width: 8px; height: 8px; border-radius: 50%; background: var(--neon-cyan); box-shadow: 0 0 10px var(--neon-cyan);"></span>
                    <span class="font-ui" style="color: var(--neon-cyan); font-size: 0.75rem;">"Online"</span>
                </div>
            </div>
        </footer>
    }
}
