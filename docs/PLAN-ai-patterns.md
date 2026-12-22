# Plan: Vol. 10 · AI App Patterns

Status **2026-12-04**: written. 18 notes in `content/ai/` (`01_facts.py`, `02_build.py`, `03_trust.py`, `04_run.py`),
journal key `ai`, URL `/ai/`, skin `theme-ai` in `public/assets/bujo.css`.

## Shape

Same note format as the other Series 1 volumes (problem, analogy, how it works, gains vs losses, nine ratings,
pitfalls, when to use it, quiz) in the updated shape: a short code sample, a situational quiz question, **try it**,
**remember** and sources on every note. No then & now boxes: the field is under three years old, so there is no old
book to compare with. Where the idea has older roots the note links to the earlier volume (`related`).

- **Paper**: a prompt notebook. Lilac paper ruled like a chat transcript with a red margin line, titles in Space Mono,
  a “stop_reason: end_turn” stamp on the TL;DR. Palette: violet pen, coral, teal (`--cover-ai` / `--band-ai`).
- **Ratings** (`AI_ATTRS`): simplicity, answer quality, consistency, safety, speed, low cost, testability,
  observability, evolvability.
- **Example thread**: the homeware shop from Vol. 9 and its customer support assistant. Policies used: unused items
  back within 60 days, opened electricals 30 days, faulty goods under a two-year legal guarantee; kettle €39, mug €4.
- **Code**: short Python with a generic `llm()` client; model and tool names are examples. Prices and limits differ by
  provider, so the notes teach the shape and tell the reader to check the price list.

## The 18 notes

| # | Collection | Note | Slug |
| --- | --- | --- | --- |
| 01 | Giving the model facts | Retrieval-Augmented Generation | `rag` |
| 02 | Giving the model facts | Chunking & Embeddings | `chunking-embeddings` |
| 03 | Giving the model facts | Hybrid Search & Reranking | `hybrid-search-reranking` |
| 04 | Giving the model facts | Context Management | `context-management` |
| 05 | Making it do work | Prompt Chaining | `prompt-chaining` |
| 06 | Making it do work | Routing | `routing` |
| 07 | Making it do work | Tool Use (Function Calling) | `tool-use` |
| 08 | Making it do work | The Agent Loop | `agent-loop` |
| 09 | Making it do work | Orchestrator and Workers | `orchestrator-workers` |
| 10 | Making it do work | Human in the Loop | `human-in-the-loop` |
| 11 | Trusting the output | Structured Output | `structured-output` |
| 12 | Trusting the output | Eval Sets | `eval-sets` |
| 13 | Trusting the output | LLM-as-Judge | `llm-as-judge` |
| 14 | Trusting the output | Guardrails | `guardrails` |
| 15 | Trusting the output | Prompt Injection Defence | `prompt-injection-defence` |
| 16 | Running it | Prompt Caching | `prompt-caching` |
| 17 | Running it | Model Cascade & Fallback | `model-cascade` |
| 18 | Running it | Tracing & Observability | `llm-tracing` |

Reserve list (swap in or add later): evaluator-optimizer, parallelisation (sectioning and voting), semantic caching,
fine-tuning vs RAG vs prompting, memory for long-lived agents, MCP and tool registries, multimodal inputs, red-teaming.

## Next

- Freshness check in six months: model names, provider features (caching, structured output, MCP) and prices move fast.
- A cheat sheet (a RAG and agent checklist) and deep dives (Evals in practice, Agent safety, RAG that works) once wanted.
- Going-deeper chapters in `content/ai/deeper.py` after the deep dives exist.
