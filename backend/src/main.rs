use axum::{extract::{Path, Query, routing::get}, Router, Json};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::collections::HashMap;

#[derive(Serialize)]
struct Doc { slug: String, name: String, version: String, category: String }

#[derive(Serialize)]
struct DocDetail { slug: String, name: String, version: String, category: String, content: String }

async fn health() -> &'static str { "OK" }
async fn root() -> &'static str { "DevDocs API - Every dev doc in one place" }

async fn search_docs(Query(params): Query<HashMap<String, String>>) -> Json<Vec<Doc>> {
    let q = params.get("q").cloned().unwrap_or_default().to_lowercase();
    let docs = vec![
        Doc { slug: "react".into(), name: "React".into(), version: "18.2".into(), category: "Frontend".into() },
        Doc { slug: "nextjs".into(), name: "Next.js".into(), version: "14.2".into(), category: "Framework".into() },
        Doc { slug: "rust".into(), name: "Rust".into(), version: "1.75".into(), category: "Language".into() },
        Doc { slug: "typescript".into(), name: "TypeScript".into(), version: "5.3".into(), category: "Language".into() },
        Doc { slug: "docker".into(), name: "Docker".into(), version: "25.0".into(), category: "DevOps".into() },
        Doc { slug: "postgres".into(), name: "PostgreSQL".into(), version: "16".into(), category: "Database".into() },
        Doc { slug: "redis".into(), name: "Redis".into(), version: "7.2".into(), category: "Database".into() },
        Doc { slug: "tailwind".into(), name: "Tailwind CSS".into(), version: "3.4".into(), category: "CSS".into() },
        Doc { slug: "axum".into(), name: "Axum".into(), version: "0.7".into(), category: "Framework".into() },
        Doc { slug: "graphql".into(), name: "GraphQL".into(), version: "16".into(), category: "API".into() },
    ];
    Json(docs.into_iter().filter(|d| q.is_empty() || d.name.to_lowercase().contains(&q) || d.category.to_lowercase().contains(&q)).collect())
}

async fn get_doc(Path(slug): Path<String>) -> Json<Option<DocDetail>> {
    let content = match slug.as_str() {
        "react" => "# React\n\nA JavaScript library for building user interfaces.\n\n## Hooks\n- useState\n- useEffect\n- useContext\n- useReducer",
        "rust" => "# Rust\n\nA language empowering everyone to build reliable software.\n\n## Ownership\n- Move semantics\n- Borrowing\n- Lifetimes",
        "typescript" => "# TypeScript\n\nTypeScript is JavaScript with syntax for types.\n\n## Types\n- Interfaces\n- Enums\n- Generics",
        _ => "# Documentation\n\nContent for this documentation is being compiled.",
    };
    Json(Some(DocDetail {
        slug: slug.clone(), name: slug, version: "latest".into(), category: "General".into(), content: content.into(),
    }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::init();
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/docs", get(search_docs))
        .route("/docs/:technology", get(get_doc));
    let addr = SocketAddr::from(([0, 0, 0, 0], 3001));
    println!("DevDocs running on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}
