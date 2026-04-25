# Notex

Notex is a pedagogical engine that transforms notes, transcripts, and text into a **Directed Acyclic Graph (DAG)** of atomic concepts.

## 🎯 Project Objective
The goal is to map the "Knowledge Space" of a lecture trascript. The system identifies atomic primitives and their prerequisite dependencies, then generates a dual-layer study system:
1. **The Forward Path:** A topologically sorted deck of cards (simple → complex).
2. **The Residual Path:** A "Constraint Graph" for active recall (defending concept boundaries).

## 🏗️ Hybrid NLP Architecture

To maintain high performance and low cost, the system splits the "intelligence" into three distinct layers:

### 1. The Extraction Layer (Local NLP)
Instead of expensive LLM calls, we use **spaCy** and **Text2Onto** principles:
* **Term Extraction:** Uses C-Value/NC-Value algorithms to identify technical multi-word terms.
* **Dependency Parsing:** Identifies "Is-A" and "Part-Of" relationships using local syntactic trees.
* **Vertex Identification:** Isolates terms that appear in the definitions of others, marking them as the "primitives."

### 2. The Logic Layer (Rust Engine)
The Rust backend acts as the "Graph Orchestrator":
* **Graph Construction:** Uses the `petgraph` crate to build the initial noisy graph.
* **Transitive Reduction:** Mathematically prunes redundant edges (e.g., if A→B and B→C, it deletes A→C).
* **Topological Sort:** Generates the optimal learning sequence based on dependency depth.

### 3. The Synthesis Layer (LLM API)
The LLM is used only at the very end as a "Refiner":
* **Card Generation:** Takes the extracted terms and context to write high-quality flashcard definitions.
* **Atomic Inversion:** Generates "Constraint" questions (e.g., "In what specific context does this concept fail?") for the residual graph.

## 🛠️ Technical Stack


| Component | Technology | Role |
| :--- | :--- | :--- |
| **Frontend** | TypeScript / Next.js | Interactive Graph Visualization & Flashcard UI |
| **Graph UI** | React Flow / D3.js | Manual edge pruning & hierarchical layout |
| **Backend Core** | Rust (Axum) | Graph algorithms, sorting, and high-speed JSON-LD parsing |
| **Extraction** | Python (spaCy/Stanza) | Local terminology extraction & dependency parsing |
| **Logic** | Petgraph (Rust) | DAG management and Transitive Reduction |
| **Synthesis** | LLM API (4o-mini/Claude) | Final pedagogical content generation |


## 🚀 The Pipeline Workflow

1. **Upload:** User uploads a transcript via the TypeScript client.
2. **Decompose:** The Python/spaCy microservice identifies atomic concepts and linguistic dependencies.
3. **Graphing:** The Rust engine builds a DAG, removes redundant edges, and performs a topological sort.
4. **Enrichment:** The LLM receives specific concept-context pairs to generate the final Forward and Residual cards.
5. **Study:** The user reviews cards in order of increasing complexity, ensuring no "knowledge gaps" occur.

## 📉 Efficiency Gains

By using the Hybrid approach, this architecture achieves:
- **90% Reduction** in LLM API costs.
- **Sub-second** graph manipulation and sorting.
- **Zero Hallucination** in the structural hierarchy (based on actual text syntax).

