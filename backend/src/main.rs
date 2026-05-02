use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use petgraph::graph::DiGraph;
use petgraph::graph::NodeIndex;
use petgraph::visit::{DfsPostOrder, Visitable};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

// The cards tracked in the front end
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Flashcard {
    id: String,
    card_type: CardType,              // FrontBack or Cloze
    content: HashMap<String, String>, // {"front": "...", "back": "..."}
}

#[derive(Serialize, Deserialize, Debug, Clone)]
enum CardType {
    FrontBack,
    Cloze,
}

// Concepts derived from sets of flashcards
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Concept {
    id: String,
    name: String,
    // The "Edges" in our Graph
    prerequisites: Vec<String>, // List of Concept IDs
    flashcards: Vec<Flashcard>,
    complexity_score: f32, // Calculated or assigned
}

// 1. Example JSON Payload (for testing)
/*
[
  {
    "id": "fc_1",
    "card_type": "FrontBack",
    "content": {"front": "What is a Variable?", "back": "A named storage location."}
  },
  {
    "id": "fc_2",
    "card_type": "FrontBack",
    "content": {"front": "What is a Pointer?", "back": "A variable that stores a memory address."}
  },
  {
    "id": "fc_3",
    "card_type": "FrontBack",
    "content": {"front": "What is Dereferencing?", "back": "Accessing the value at a pointer address."}
  }
]

Extract concepts: Variable, Pointer, Address, Dereferencing
Order: Variable <- Pointer/Address <- Dereferencing
*/

async fn health_check() -> (StatusCode, &'static str) {
    (StatusCode::OK, "Notex Backend is online\n")
}

fn perform_topological_sort(concepts: Vec<Concept>) -> Vec<Concept> {
    let mut graph = DiGraph::<String, ()>::new();
    let mut nodes = HashMap::new();

    // 1. Map concepts to graph nodes
    for c in &concepts {
        let idx = graph.add_node(c.id.clone());
        nodes.insert(c.id.clone(), idx);
    }

    // 2. Add edges
    for c in &concepts {
        for pre in &c.prerequisites {
            if let Some(&pre_idx) = nodes.get(pre) {
                let target_idx = *nodes.get(&c.id).unwrap();
                graph.add_edge(pre_idx, target_idx, ());
            }
        }
    }

    // 3. Proper Multi-Root Traversal
    let mut sorted_indices = Vec::new();
    let mut visited = HashSet::new();
    // Initialize with a dummy index or just use a loop-based visitor
    let mut dfs = DfsPostOrder::default();

    for node in graph.node_indices() {
        if !visited.contains(&node) {
            // This is the correct way to re-start the DFS for disconnected components
            dfs.move_to(node);
            while let Some(nx) = dfs.next(&graph) {
                if visited.insert(nx) {
                    sorted_indices.push(nx);
                }
            }
        }
    }

    // Post-order reversed = Topological Sort
    sorted_indices.reverse();

    // 4. Map back to cloned Concepts
    sorted_indices
        .into_iter()
        .filter_map(|idx| {
            let id = &graph[idx];
            concepts.iter().find(|c| &c.id == id).cloned()
        })
        .collect()
}

async fn create_concept(Json(cards): Json<Vec<Flashcard>>) -> (StatusCode, Json<Vec<Concept>>) {
    let mut concepts = Vec::new();

    // 2. Map Flashcards to Concepts via spaCy
    for card in cards {
        // In reality, you'd call:
        // let extracted = reqwest::get("http://extraction:8000/extract").json::<ExtractedData>().await;

        // Mock extraction logic for the test:
        let name = card
            .content
            .get("front")
            .unwrap_or(&"Unknown".to_string())
            .clone();

        let prerequisites = if name.contains("Pointer") {
            vec!["Variable".to_string()]
        } else if name.contains("Dereferencing") {
            vec!["Pointer".to_string()]
        } else {
            vec![]
        };

        concepts.push(Concept {
            id: name.clone(), // Using name as ID for the sort test
            name,
            prerequisites,
            flashcards: vec![card],
            complexity_score: 0.0,
        });
    }

    // 3. Topological Sort
    let sorted_concepts = perform_topological_sort(concepts);

    (StatusCode::CREATED, Json(sorted_concepts))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/concepts", post(create_concept))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([1, 0, 0, 0], 8080));
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
