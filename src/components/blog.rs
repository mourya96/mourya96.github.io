// src/components/blog.rs
use leptos::prelude::*;
use crate::generated::posts::{POSTS, READING_TIMES};

#[component]
pub fn BlogList() -> impl IntoView {
    let (active_tag, set_active_tag) = signal::<Option<String>>(None);

    let all_tags: Vec<String> = {
        let mut tags: Vec<String> = POSTS.iter()
            .flat_map(|p| p.tags.iter().map(|t| t.to_string()))
            .collect();
        tags.sort();
        tags.dedup();
        tags
    };

    view! {
        <div style="min-height: 100vh; padding-top: 6rem;">
            // ── Page header ──
            <div style="border-bottom: 1px solid var(--border-color); padding-bottom: 4rem;">
                <div class="container animate-fade-in">
                    <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 1.5rem;">
                        <span class="font-ui" style="color: var(--neon-cyan);">"WRITING //"</span>
                        <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
                    </div>
                    <h1 class="font-display" style="font-size: clamp(4rem, 8vw, 6rem); color: var(--text-main); line-height: 1; margin-bottom: 1.5rem;">"BLOG"</h1>
                    <p class="prose" style="max-width: 600px;">
                        "Notes on ML research, systems engineering, and whatever I'm currently breaking on my Linux machine."
                    </p>

                    {(!all_tags.is_empty()).then(|| {
                        let tags = all_tags.clone();
                        view! {
                            <div style="display: flex; flex-wrap: wrap; gap: 1rem; margin-top: 3rem;">
                                <button
                                    class="font-ui"
                                    style=move || format!(
                                        "font-size: 0.75rem; padding: 0.5rem 1.5rem; background: transparent; border: 1px solid {}; color: {}; cursor: none; transition: all 0.3s;",
                                        if active_tag.get().is_none() { "var(--neon-cyan)" } else { "var(--border-color)" },
                                        if active_tag.get().is_none() { "var(--neon-cyan)" } else { "var(--text-muted)" }
                                    )
                                    on:click=move |_| set_active_tag.set(None)
                                >
                                    "ALL"
                                </button>
                                {tags.into_iter().map(|tag| {
                                    let tag_clone = tag.clone();
                                    let tag_clone2 = tag.clone();
                                    view! {
                                        <button
                                            class="font-ui"
                                            style=move || format!(
                                                "font-size: 0.75rem; padding: 0.5rem 1.5rem; background: transparent; border: 1px solid {}; color: {}; cursor: none; transition: all 0.3s;",
                                                if active_tag.get().as_deref() == Some(&tag_clone) { "var(--neon-cyan)" } else { "var(--border-color)" },
                                                if active_tag.get().as_deref() == Some(&tag_clone) { "var(--neon-cyan)" } else { "var(--text-muted)" }
                                            )
                                            on:click={
                                                let t = tag_clone2.clone();
                                                move |_| set_active_tag.set(Some(t.clone()))
                                            }
                                        >
                                            {tag.to_uppercase()}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    })}
                </div>
            </div>

            // ── Post grid ──
            <div class="container section-py animate-fade-in delay-200">
                {move || {
                    let tag_filter = active_tag.get();
                    let filtered: Vec<_> = POSTS.iter().enumerate()
                        .filter(|(_, p)| {
                            tag_filter.as_ref().map_or(true, |t| p.tags.contains(&t.as_str()))
                        })
                        .collect();

                    if filtered.is_empty() {
                        return view! {
                            <div style="text-align: center; padding: 6rem 0;">
                                <p class="font-display" style="font-size: 3rem; color: var(--border-color);">"NO POSTS YET"</p>
                                <p class="font-ui" style="color: var(--text-muted); margin-top: 1rem;">
                                    "Write a .md file in posts/ and rebuild."
                                </p>
                            </div>
                        }.into_any();
                    }

                    view! {
                        <div class="card-grid">
                            {filtered.into_iter().map(|(i, post)| {
                                let reading_time = READING_TIMES.get(i).copied().unwrap_or(1);
                                let slug = post.slug;
                                view! {
                                    <a href=format!("/blog/{}", slug) class="glass-card">


                                        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem;">
                                            <span class="font-ui" style="color: var(--text-muted); font-size: 0.75rem;">{post.date}</span>
                                            <span class="font-ui" style="color: var(--neon-cyan); font-size: 0.75rem;">{format!("{} MIN READ", reading_time)}</span>
                                        </div>

                                        <h2 class="card-title font-display" style="color: var(--text-main); margin-bottom: 1rem;">
                                            {post.title}
                                        </h2>

                                        {post.summary.map(|s| view! {
                                            <p class="card-desc">
                                                {s}
                                            </p>
                                        })}

                                        <div style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: auto;">
                                            {post.tags.iter().map(|t| view! {
                                                <span class="font-ui" style="font-size: 0.65rem; background: rgba(255,255,255,0.05); padding: 0.3rem 0.6rem; border-radius: 2px; color: var(--text-muted);">
                                                    {*t}
                                                </span>
                                            }).collect_view()}
                                        </div>
                                    </a>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>
        </div>
    }
}
