// src/components/blog_preview.rs
// Shows the 3 most recent posts on the home page.
use leptos::prelude::*;
use crate::generated::posts::{POSTS, READING_TIMES};

#[component]
pub fn BlogPreview() -> impl IntoView {
    let recent: Vec<_> = POSTS.iter().enumerate().take(3).collect();

    if recent.is_empty() {
        return view! { <div></div> }.into_any();
    }

    view! {
        <section id="blog" class="container section-py animate-fade-in delay-200">
            <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 2rem;">
                <span class="font-ui" style="color: var(--neon-purple);">"05 //"</span>
                <h2 class="font-display" style="font-size: 4rem; color: var(--text-main);">"WRITING"</h2>
                <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
                <a href="/blog" class="font-ui" style="color: var(--text-muted); text-decoration: none; font-size: 0.75rem; transition: color 0.3s;" onmouseover="this.style.color='var(--neon-purple)'" onmouseout="this.style.color='var(--text-muted)'">
                    "ALL POSTS →"
                </a>
            </div>
            <p class="prose" style="margin-bottom: 3rem;">
                "Notes on ML, systems, and whatever I'm currently breaking."
            </p>

            <div class="card-grid">
                {recent.into_iter().map(|(i, post)| {
                    let reading_time = READING_TIMES.get(i).copied().unwrap_or(1);
                    let slug = post.slug;
                    view! {
                        <a href=format!("/blog/{}", slug) class="glass-card">


                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem;">
                                <span class="font-ui" style="color: var(--text-muted); font-size: 0.75rem;">{post.date}</span>
                                <span class="font-ui" style="color: var(--neon-purple); font-size: 0.75rem;">{format!("{} MIN", reading_time)}</span>
                            </div>
                            <h3 class="card-title font-display" style="color: var(--text-main);">
                                {post.title}
                            </h3>
                            <div style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: auto;">
                                {post.tags.iter().take(3).map(|t| view! {
                                    <span class="font-ui" style="font-size: 0.65rem; background: rgba(255,255,255,0.05); padding: 0.3rem 0.6rem; border-radius: 2px; color: var(--text-muted);">
                                        {*t}
                                    </span>
                                }).collect_view()}
                            </div>
                        </a>
                    }
                }).collect_view()}
            </div>
        </section>
    }.into_any()
}
