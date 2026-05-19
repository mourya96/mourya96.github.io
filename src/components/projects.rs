use leptos::prelude::*;

struct Project {
    num:    &'static str,
    title:  &'static str,
    sub:    &'static str,
    desc:   &'static str,
    tags:   &'static [&'static str],
    status: &'static str,
    color:  &'static str, // CSS color var name like var(--neon-cyan)
    link:   Option<&'static str>,
}

const PROJECTS: &[Project] = &[
    Project {
        num:    "01",
        title:  "NeuroSQL",
        sub:    "PostgreSQL MCP Server · Dec 2025",
        desc:   "Built a Model Context Protocol (MCP) server exposing PostgreSQL as a structured tool interface for LLM agents. Self-hosted a Qwen2.5-7B model using vLLM for autonomous natural-language query generation.",
        tags:   &["Python", "MCP SDK", "FastAPI", "PostgreSQL", "Docker", "vLLM", "Qwen2.5"],
        status: "COMPLETED",
        color:  "var(--neon-green)",
        link:   None,
    },
    Project {
        num:    "02",
        title:  "Scholar.AI",
        sub:    "Agentic Search Engine · Nov 2025",
        desc:   "Created an Agentic AI-based search engine to find and summarize relevant research papers using natural language. Implemented a FastAPI service fetching from arXiv, utilizing vLLM and Qdrant for LLM summarization.",
        tags:   &["FastAPI", "vLLM", "Qdrant", "HuggingFace"],
        status: "COMPLETED",
        color:  "var(--neon-cyan)",
        link:   None,
    },
    Project {
        num:    "03",
        title:  "Multilingual Whisper Fine-Tuning",
        sub:    "Speech Recognition · 2025",
        desc:   "Fine-tuned OpenAI Whisper for multilingual ASR using LoRA on HuggingFace Transformers. Co-authored a paper on Speech Separation using Variational CNNs.",
        tags:   &["Python", "HuggingFace", "LoRA", "CUDA", "PyTorch"],
        status: "PUBLISHED",
        color:  "var(--neon-magenta)",
        link:   None,
    },
    Project {
        num:    "04",
        title:  "AI Content Detector",
        sub:    "Ensemble Scoring · Jan 2026",
        desc:   "Developed an AI Content Detector by fine-tuning DeBERTa on 50k abstracts. Achieved 0.90 F1-score with a dual-level sentence/document architecture served via a real-time FastAPI REST API.",
        tags:   &["PyTorch", "DeBERTa", "FastAPI", "NLP"],
        status: "COMPLETED",
        color:  "var(--neon-purple)",
        link:   None,
    },
];

#[component]
pub fn Projects() -> impl IntoView {
    view! {
        <section id="projects" class="container section-py animate-fade-in delay-200">
            <div style="display: flex; align-items: center; gap: 1rem; margin-bottom: 4rem;">
                <span class="font-ui" style="color: var(--neon-magenta);">"02 //"</span>
                <h2 class="font-display" style="font-size: 4rem; color: var(--text-main);">"PROJECTS"</h2>
                <div style="flex: 1; height: 1px; background: var(--border-color);"></div>
            </div>

            <div class="card-grid">
                {PROJECTS.iter().map(|p| view! {
                    <a href=p.link.unwrap_or("#") class="glass-card">
                        <div style="display: flex; justify-content: space-between; align-items: start; margin-bottom: 1.5rem;">
                            <span class="font-display" style="font-size: 3rem; color: var(--neon-magenta); line-height: 1;">
                                {p.num}
                            </span>
                            <span class="font-ui" style=format!("color: {}; font-size: 0.7rem; padding: 0.2rem 0.6rem; border: 1px solid {}; border-radius: 4px;", p.color, p.color)>
                                {p.status}
                            </span>
                        </div>
                        
                        <h3 class="card-title font-display" style="color: var(--text-main);">
                            {p.title}
                        </h3>
                        <div class="font-ui" style="color: var(--text-muted); font-size: 0.75rem; margin-bottom: 1rem;">
                            {p.sub}
                        </div>
                        
                        <p class="card-desc">
                            {p.desc}
                        </p>
                        
                        <div style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: auto;">
                            {p.tags.iter().map(|t| view! {
                                <span class="font-ui" style="font-size: 0.65rem; background: rgba(255,255,255,0.05); padding: 0.3rem 0.6rem; border-radius: 2px;">
                                    {*t}
                                </span>
                            }).collect_view()}
                        </div>
                    </a>
                }).collect_view()}
            </div>
        </section>
    }
}
