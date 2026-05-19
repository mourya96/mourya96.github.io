// src/components/post.rs
use leptos::prelude::*;
use crate::generated::posts::{find_post, POSTS, READING_TIMES};

#[component]
pub fn PostPage(slug: String) -> impl IntoView {
    let post = find_post(&slug);

    let reading_time = POSTS.iter().position(|p| p.slug == slug)
        .and_then(|i| READING_TIMES.get(i).copied())
        .unwrap_or(1);

    match post {
        None => view! {
            <div style="min-height: 100vh; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2rem; padding-top: 4rem;">
                <p class="font-display text-gradient" style="font-size: 8rem; line-height: 1;">"404"</p>
                <p class="font-ui" style="color: var(--text-muted); font-size: 0.85rem;">"Post not found"</p>
                <a href="/blog" class="btn-neon">
                    "← BACK TO BLOG"
                </a>
            </div>
        }.into_any(),

        Some(post) => {
            let html = post.html;

            view! {
                <div style="min-height: 100vh; padding-top: 4rem;">

                    // ── Article header ──
                    <div class="container animate-fade-in" style="padding-top: 4rem;">

                        <a href="/blog" class="font-ui" style="display: inline-flex; align-items: center; gap: 0.5rem; font-size: 0.75rem; color: var(--text-muted); text-decoration: none; margin-bottom: 2rem; transition: color 0.3s;" onmouseover="this.style.color='var(--neon-cyan)'" onmouseout="this.style.color='var(--text-muted)'">
                            "← BLOG"
                        </a>

                        <div style="display: flex; flex-wrap: wrap; items-center: center; gap: 1rem; margin-bottom: 1.5rem;">
                            <span class="font-ui" style="color: var(--text-muted); font-size: 0.75rem;">{post.date}</span>
                            <span style="color: var(--border-color);">"/"</span>
                            <span class="font-ui" style="color: var(--neon-cyan); font-size: 0.75rem;">
                                {format!("{} MIN READ", reading_time)}
                            </span>
                        </div>

                        <h1 class="font-display" style="font-size: clamp(2.5rem, 6vw, 5rem); color: var(--text-main); line-height: 1.1; margin-bottom: 2rem; max-width: 900px;">
                            {post.title}
                        </h1>

                        <div style="display: flex; flex-wrap: wrap; gap: 0.8rem; margin-bottom: 3rem;">
                            {post.tags.iter().map(|t| view! {
                                <span class="font-ui" style="font-size: 0.75rem; color: var(--neon-magenta); border: 1px solid var(--neon-magenta); padding: 0.3rem 0.8rem;">
                                    {*t}
                                </span>
                            }).collect_view()}
                        </div>

                        {post.summary.map(|s| view! {
                            <p class="prose" style="max-width: 800px; margin-bottom: 3rem; border-left: 2px solid var(--neon-purple); padding-left: 1.5rem; font-style: italic;">
                                {s}
                            </p>
                        })}

                        <div style="height: 1px; width: 100%; max-width: 800px; background: linear-gradient(90deg, var(--neon-cyan), transparent); margin-bottom: 4rem;"></div>
                    </div>

                    // ── Article body ──
                    <div class="container animate-fade-in delay-200" style="padding-bottom: 6rem;">
                        <div class="prose" style="max-width: 800px;" inner_html=html>
                        </div>
                    </div>
                </div>
            }.into_any()
        }
    }
}
