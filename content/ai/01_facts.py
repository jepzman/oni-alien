# Vol. 10 · Giving the model facts: RAG, Chunking & Embeddings, Hybrid Search & Reranking, Context Management.
# The shop: the homeware chain from Vol. 9 (web store, 30 shops). The app: its customer support assistant, which answers
# questions about orders, returns and products. Policies used throughout: unused items back within 60 days; opened
# electricals within 30 days; faulty goods under a two-year legal guarantee. Kettle €39, mug €4.

# ------------------------------------------------------------------ 01 RAG
rag_problem = Doodle(760, 260, "Doodle of the support assistant answering without the shop's documents. A customer asks whether a kettle used 40 days ago can be returned. The model answers from general knowledge: 'Yes, within 60 days'. The real policy gives opened electricals only 30 days, so the answer is confident and wrong.",
                     "The model has never read your returns policy. It will answer anyway.")
rag_problem.box(20, 50, 220, 90, "customer", "blue", sub="“used my kettle 40 days ago, can I return it?”", size=20, subsize=13)
rag_problem.arrow(246, 95, 346, 95)
rag_problem.box(352, 50, 170, 90, "model", "y", sub="knows the internet, not our policy", size=22, subsize=13)
rag_problem.arrow(528, 95, 598, 95)
rag_problem.box(604, 50, 140, 90, "“Yes, 60 days!”", "pink", size=19)
rag_problem.note(436, 180, "policy: opened electricals 30 days", "red")
rag_problem.note(436, 215, "confident, fluent, wrong", "pen")

rag_analogy = Doodle(760, 250, "Doodle comparing a closed-book exam with an open-book exam. In the closed-book exam the student answers from memory and sometimes invents details. In the open-book exam the student looks up the right page first, then writes the answer and says which page it came from.",
                     "Closed book: answer from memory. Open book: find the page, then answer from it.")
rag_analogy.icon("book", 40, 40, 1.4, fill="blue")
rag_analogy.note(80, 150, "closed book", "red")
rag_analogy.note(80, 175, "from memory, maybe invented", "pen")
rag_analogy.icon("cabinet", 330, 40, 1.4, fill="green")
rag_analogy.arrow(420, 80, 520, 80)
rag_analogy.box(526, 40, 200, 80, "page 14", "y", sub="“opened electricals: 30 days”", size=20, subsize=13)
rag_analogy.note(380, 150, "open book", "green")
rag_analogy.note(380, 175, "look up first, then answer, cite the page", "pen")

rag_how = Doodle(760, 290, "Retrieval-augmented generation. The question is turned into a vector. A search of the vector index returns the five closest chunks of the shop's documents. The prompt is built from instructions, those chunks and the question. The model answers and cites chunk ids. A separate offline step splits documents into chunks and embeds them into the index.",
                 "Search first, then ask. The model only has to read what the search found.")
rag_how.box(14, 60, 120, 70, "question", "blue", size=19)
rag_how.arrow(138, 95, 188, 95, label="embed", lx=163, ly=78)
rag_how.db(250, 72, "index", w=100)
rag_how.arrow(304, 95, 366, 95, label="top 5", lx=335, ly=78)
rag_how.box(372, 60, 140, 70, "5 chunks", "y", sub="with ids", size=19, subsize=13)
rag_how.arrow(518, 95, 566, 95)
rag_how.box(572, 50, 172, 90, "prompt", "green", sub="rules + chunks + question", size=21, subsize=13)
rag_how.arrow(658, 146, 658, 196, label="model", lx=700, ly=176)
rag_how.box(560, 202, 184, 62, "answer [returns-3]", "pink", size=17)
rag_how.line("M14 190 H520", dash=True)
rag_how.note(267, 214, "offline: split documents, embed, store", "pen")
rag_how.box(40, 228, 130, 46, "documents", "paper", size=16)
rag_how.arrow(176, 251, 250, 251)
rag_how.box(256, 228, 120, 46, "chunks", "paper", size=16)
rag_how.arrow(382, 251, 452, 251)
rag_how.note(484, 256, "→ index", "green")

RAG = dict(
    slug="rag",
    kicker="a.k.a. “open-book prompting”",
    tldr="<b>Retrieval-augmented generation</b> searches your own documents for the passages that match the question, puts them in the prompt, and tells the model to answer <b>only from them</b> and cite them. It beats retraining for knowledge: you update a document and the next answer changes. It fails in two ways: the search finds the wrong passages, or the model ignores the right ones.",
    chips=[("Family", "giving the model facts"), ("Origin", "Lewis et al., 2020"), ("Lives in", "a vector index, a search engine or pgvector, plus one prompt"), ("Pairs with", "chunking, hybrid search, evals")],
    problem="""  <p class="lead">The shop's support assistant is a plain model call. A customer writes: <i>“I used my kettle 40 days ago. Can I return it?”</i> The model has read a lot of returns policies, just not <b>this</b> one. It answers “yes, within 60 days”, politely and with confidence. The real rule gives <span class="hl-pink">opened electricals 30 days</span>, and a faulty kettle two years.</p>
  <ul>
    <li><b>Missing facts</b>: prices, policies and stock were never in the model's training data.</li>
    <li><b>Stale facts</b>: even what it did read stopped changing the day training ended.</li>
    <li><b>No source</b>: a fluent wrong answer looks the same as a right one, and nobody can check it.</li>
  </ul>""",
    problem_figs=[rag_problem],
    analogy_side="open book",
    analogy="""  <p>A <b>closed-book</b> exam tests what the student remembers, and a student who half-remembers will fill the gap with something plausible. An <b>open-book</b> exam lets them find the right page first. The answer is only as good as the page they found, and they must say which page it was.</p>
  <ul>
    <li>A good student still reads the page and does not add things that are not on it.</li>
    <li>A fast librarian matters as much as a clever student.</li>
  </ul>""",
    analogy_figs=[rag_analogy],
    map=[("The exam question", "The customer's message"),
         ("The library", "Your documents, split into chunks and indexed"),
         ("Finding the page", "Search: embed the question, fetch the nearest chunks"),
         ("The page in front of you", "The retrieved chunks pasted into the prompt"),
         ("“Cite the page”", "The instruction to answer only from the sources and name their ids")],
    how_side="search, build the prompt, answer, cite",
    how="""  <p>There are two halves. <b>Offline</b>, documents are split into chunks, each chunk is turned into a vector (an embedding), and both are stored in an index. <b>Online</b>, the question is embedded the same way, the index returns the closest chunks, and the prompt is assembled from fixed instructions, those chunks and the question.</p>""",
    how_figs=[rag_how],
    steps=[("Index the documents", "Split, embed and store each chunk with its id, source and date. Rebuild when a document changes."),
           ("Embed the question", "Use the same embedding model that built the index."),
           ("Retrieve the top few", "Take 3 to 8 chunks; more is not better (see context management)."),
           ("Build one prompt", "Rules first, then the sources with ids, then the question."),
           ("Answer and cite", "Tell the model to say “I don't know” if the sources don't answer, and to name the ids it used."),
           ("Check the citations", "Reject an answer that cites an id you didn't send.")],
    vocab=[("Embedding", "A list of numbers that places a piece of text so that similar meanings sit close together."),
           ("Chunk", "One piece of a document, small enough to fit in the prompt and big enough to make sense alone."),
           ("Top-k", "The k closest chunks the search returns."),
           ("Grounding", "Making the answer rest on supplied text rather than on the model's memory."),
           ("Citation", "The chunk id the answer points to, so a person can check it."),
           ("Hallucination", "A fluent statement that nothing in the context or the world supports.")],
    code=dict(file="support/answer.py", note="Python · generic client", src="""
SYSTEM = (
    "You answer customer questions for a homeware shop. "
    "Use ONLY the sources below. Cite the id of each source you use, like [returns-3]. "
    "If the sources do not answer the question, say you don't know and offer a human."
)

def answer(question: str) -> str:
    hits = index.search(embed(question), k=5)       # top 5 chunks
    sources = "\\n\\n".join(f"[{h.id}] {h.text}" for h in hits)
    reply = llm(system=SYSTEM, user=f"Sources:\\n{sources}\\n\\nQuestion: {question}")
    if not cites_only(reply, {h.id for h in hits}):  # cited something we never sent
        return HANDOFF_TO_HUMAN
    return reply
"""),
    tools="tools: pgvector, Elasticsearch/OpenSearch, Qdrant, Weaviate, Pinecone, Chroma, LanceDB; frameworks LlamaIndex, LangChain, Haystack; or ~50 lines of your own.",
    gains=["<b>Answers from your facts</b>: policies, prices and stock come from your documents.",
           "<b>Updates are instant</b>: change a document and the next answer changes. No retraining.",
           "<b>Checkable</b>: every claim can point at the chunk it came from.",
           "<b>Access control fits</b>: filter chunks by who is asking before they reach the prompt."],
    losses=["<b>Two things to get right</b>: retrieval quality and generation quality, each failing on its own.",
            "<b>More tokens per call</b>: every answer carries its sources.",
            "<b>An index to run</b>: ingestion, refresh and deletes are a small pipeline.",
            "<b>Still can be wrong</b>: the model may misread or ignore the chunk."],
    baseline="Each line compares <b>a plain model call</b> to <b>the same call with retrieved sources and citations</b>.",
    ratings=[(5, 3, "One call becomes search plus call plus checks."),
             (2, 4, "Answers rest on the shop's own text."),
             (2, 3, "Same sources, similar answer; retrieval can still shift."),
             (2, 3, "Citations help; retrieved text is a new way in (see prompt injection)."),
             (4, 3, "A search step and more tokens add delay."),
             (4, 3, "Sources add tokens to every call."),
             (2, 3, "You can score retrieval and answers separately."),
             (2, 4, "You can log which chunks produced which answer."),
             (2, 4, "New documents need no code; a new model is one setting.")],
    pitfalls=[("Retrieval never tested", "Teams tune the prompt for weeks while the right chunk isn't even in the top 5.", "measure recall@k on real questions before touching the prompt."),
              ("No “I don't know” path", "With nothing relevant retrieved, the model fills the gap from memory.", "instruct it to refuse, and hand over to a human when the best score is low."),
              ("Stale index", "The policy changed in March; the index still holds the old page.", "re-embed on change, store dates, and delete by document id."),
              ("Everyone sees everything", "A chunk from an internal page is shown to a customer.", "filter by permission in the search, not in the prompt.")],
    use=["Answers must come from documents that change.",
         "You need citations a person can check.",
         "The corpus is too big for the prompt.",
         "Different users may see different documents."],
    skip=["The whole corpus fits in the prompt and is cached: just include it.",
          "The question needs every record (“how many orders last week?”): use SQL or a tool.",
          "You need a tone or format, not facts: write a better prompt or fine-tune."],
    related=["<b>Chunking &amp; embeddings</b>", "<b>Hybrid search &amp; reranking</b>", "<b>Context management</b>", "<b>Eval sets</b>", "<b>Prompt injection defence</b>"],
    quiz=[("Why does RAG often beat retraining for company knowledge?", "You change a document and the next answer changes; nothing needs retraining, and answers can cite their source."),
          ("What are the two places RAG can fail?", "Retrieval (the right chunk isn't found) and generation (the model ignores or misreads it)."),
          ("What should the model do if the sources don't answer the question?", "Say it doesn't know and hand over, instead of answering from memory."),
          ("Where should access control be applied?", "In the search filter, before chunks reach the prompt.")],
    quiz_sit=[("Customers report that the assistant still quotes last year's delivery charges, although the page was updated in January. Where do you look first?",
               "At the index, not the prompt: check whether the old chunk is still stored (re-embed on change and delete by document id), whether chunks carry a date, and whether retrieval returns the old chunk above the new one. Add that question to the eval set.")],
    try_it="Take 20 real support questions and the page that answers each. Build the index with any library, then count how often the right page is in the top 5. Only then write the prompt, and compare answers with and without the sources.",
    remember="<span class=\"hl\">Open book</span>: find the page first, answer from it, say which page it was.",
    sources=["Patrick Lewis et al., “Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks” (2020).",
             "Chip Huyen, <i>AI Engineering</i> (2025), chapter on RAG and agents.",
             "Anthropic, “Introducing Contextual Retrieval” (2024).",
             "Jason Liu et al., “Lost in the Middle: How Language Models Use Long Contexts” (2023)."],
)

# ------------------------------------------------------------------ 02 Chunking and embeddings
ch_problem = Doodle(760, 260, "Doodle of a returns policy page cut by a fixed 200-character rule. The cut falls in the middle of a sentence: one chunk ends 'opened electricals can be returned within' and the next begins '30 days; unopened within 60 days'. A search for the rule finds neither chunk as a good match.",
                    "Cut by character count, and the rule is sliced in half.")
ch_problem.box(20, 40, 700, 56, "Returns policy: opened electricals can be returned within | 30 days…", "paper", size=17)
ch_problem.arrow(250, 100, 250, 150)
ch_problem.arrow(520, 100, 520, 150)
ch_problem.box(20, 156, 400, 56, "chunk 1: “…can be returned within”", "pink", size=16)
ch_problem.box(430, 156, 310, 56, "chunk 2: “30 days; faulty…”", "pink", size=16)
ch_problem.note(380, 242, "neither chunk answers “how long for a kettle?”", "red")

ch_analogy = Doodle(760, 250, "Doodle comparing index cards with torn pages. Index cards each carry one complete idea with a heading, so a card pulled from the drawer makes sense alone. Pages torn at random lines start and end mid-sentence and make no sense alone.",
                    "One idea per index card, with a heading. Not pages torn at random.")
ch_analogy.box(30, 50, 300, 130, "torn at random", "pink", sub="“…returned within / 30 days; faulty…”", size=21, subsize=14)
ch_analogy.note(180, 215, "makes no sense alone", "red")
ch_analogy.box(420, 40, 300, 60, "Returns · opened electricals", "green", sub="30 days from delivery", size=17, subsize=13)
ch_analogy.box(430, 112, 300, 60, "Returns · faulty goods", "green", sub="two years, free repair or refund", size=17, subsize=13)
ch_analogy.note(580, 215, "each card stands alone", "green")

ch_how = Doodle(760, 310, "Chunking and embedding. A document is split along its headings into sections, long sections are split again at paragraph breaks with a small overlap, and each chunk gets a prefix with the document title and section heading. Each chunk is embedded into a vector with metadata for source, date and audience, and stored in the index.",
                "Split on structure, add the heading back, embed, and keep the metadata.")
ch_how.box(14, 70, 130, 80, "page", "blue", sub="title + headings", size=21, subsize=13)
ch_how.arrow(148, 110, 196, 110, label="split", lx=172, ly=92)
ch_how.box(202, 70, 150, 80, "chunks", "y", sub="by heading", size=21, subsize=13)
ch_how.arrow(358, 110, 406, 110, label="prefix", lx=382, ly=92)
ch_how.box(412, 70, 150, 80, "chunk + title", "green", sub="Returns › Electricals", size=17, subsize=12)
ch_how.arrow(568, 110, 616, 110, label="embed", lx=592, ly=92)
ch_how.db(678, 82, "index", w=100)
ch_how.table(200, 176, "chunk row", ["id · returns-3", "text", "vector [0.12, -0.8, …]", "source · date · audience"], w=330, fill="y", row=22, size=14)
ch_how.note(630, 230, "filter by audience, date", "pen")

CHUNK = dict(
    slug="chunking-embeddings",
    kicker="a.k.a. “how to cut the documents up”",
    tldr="An <b>embedding</b> turns a piece of text into a list of numbers so that texts with similar meaning sit close together. <b>Chunking</b> decides which pieces get embedded. Cut along the document's own structure, keep each chunk <b>able to stand alone</b> (add the title and heading back), and store metadata for filtering. Most “bad AI answers” in RAG are bad chunks.",
    chips=[("Family", "giving the model facts"), ("Lives in", "the ingestion half of every RAG system"), ("Typical size", "200 to 500 tokens per chunk, a little overlap"), ("Pairs with", "RAG, hybrid search")],
    problem="""  <p class="lead">The first version of the shop's index cuts every page every 200 characters. The returns page is cut in the middle of the rule: one chunk ends <i>“opened electricals can be returned within”</i>, the next starts <i>“30 days”</i>. A customer asks about a kettle, and <span class="hl-pink">neither chunk</span> looks like an answer to the search.</p>
  <ul>
    <li><b>Meaning split in two</b>: a rule and its number end up in different chunks.</li>
    <li><b>Context lost</b>: a chunk that says “30 days” doesn't say what the 30 days is for.</li>
    <li><b>Too big is as bad</b>: a whole page in one vector matches everything a little and nothing well.</li>
  </ul>""",
    problem_figs=[ch_problem],
    analogy_side="index cards",
    analogy="""  <p>Studying from <b>index cards</b> works because each card holds one complete idea with a heading. Tear a textbook into strips every ten lines and you can still shuffle them, but a strip pulled from the pile starts and ends mid-thought.</p>
  <ul>
    <li>Cards also carry a tag (“returns · electricals”) so you find them fast.</li>
    <li>If a card is too thin, add the heading back; if it is too fat, split it at a natural break.</li>
  </ul>""",
    analogy_figs=[ch_analogy],
    map=[("One idea per card", "One chunk holds one rule or one answer"),
         ("The heading on the card", "Title and section heading added to the chunk text"),
         ("The tag on the card", "Metadata: source, date, audience, product"),
         ("Card sorted by meaning", "The embedding vector, close to cards about the same thing"),
         ("Splitting a fat card", "Break at paragraphs, with a small overlap")],
    how_side="split, prefix, embed, store",
    how="""  <p>Split along the document's <b>structure</b> first (headings, list items, table rows, FAQ entries). Split again only the sections that are still too long, at paragraph or sentence breaks, with a small overlap so a rule at the edge isn't lost. Put the document title and heading in front of each chunk before embedding, and store metadata next to the vector so searches can filter.</p>""",
    how_figs=[ch_how],
    steps=[("Parse the source properly", "Keep headings, lists and tables; plain text from a PDF throws away the structure you want to cut on."),
           ("Split on structure", "One chunk per section, FAQ entry or policy clause."),
           ("Cap the size", "Over about 300 to 500 tokens, split at paragraph breaks with 10 to 15 percent overlap."),
           ("Add the heading back", "Prefix each chunk with “Document › Section”, so it makes sense alone."),
           ("Attach metadata", "Source id, URL, date, audience, language, product."),
           ("Embed and store", "Same embedding model for documents and questions; record its name and version.")],
    vocab=[("Embedding model", "The model that maps text to a vector. Changing it means re-embedding everything."),
           ("Vector", "The list of numbers (often 384 to 3,072 of them) that represents one chunk."),
           ("Cosine similarity", "How close two vectors point: the usual measure of “similar in meaning”."),
           ("Overlap", "Text repeated at the edge of neighbouring chunks, so a sentence isn't lost at a cut."),
           ("Metadata filter", "A condition on source, date or audience applied before or during the search."),
           ("Parent document", "The larger section a small chunk belongs to; sometimes returned instead of the chunk.")],
    code=dict(file="ingest/chunk.py", note="Python · generic helpers", src="""
def chunks_for(doc, max_tokens=400, overlap=0.1):
    for section in doc.sections:                    # split on headings first
        pieces = [section.text]
        if tokens(section.text) > max_tokens:       # only long sections get cut again
            pieces = split_paragraphs(section.text, max_tokens, overlap)
        for i, piece in enumerate(pieces):
            yield {
                "id": f"{doc.id}-{section.id}-{i}",
                "text": f"{doc.title} > {section.heading}\\n{piece}",   # heading back in
                "meta": {"url": doc.url, "updated": doc.updated, "audience": doc.audience},
            }
"""),
    tools="tools: unstructured, Docling, LlamaIndex node parsers, LangChain text splitters; embedding models from OpenAI, Voyage, Cohere, or open models such as BGE and E5; stores pgvector, Qdrant, Chroma.",
    gains=["<b>Right-sized matches</b>: a question finds the one clause that answers it.",
           "<b>Chunks make sense alone</b>: the model gets the heading as well as the sentence.",
           "<b>Filters work</b>: audience, date and product narrow the search before ranking.",
           "<b>Cheap to improve</b>: re-chunking is a batch job, not a model change."],
    losses=["<b>Parsing is the hard part</b>: tables and scanned PDFs lose structure.",
            "<b>Re-embedding is a migration</b>: a new embedding model means rebuilding the whole index.",
            "<b>Small chunks lose surroundings</b>: a rule may depend on a paragraph two sections up.",
            "<b>Many tunable numbers</b>: size, overlap, prefix; each needs measuring."],
    baseline="Each line compares <b>fixed 200-character slices</b> to <b>structure-aware chunks with headings and metadata</b>.",
    ratings=[(5, 3, "A parser and a few rules instead of one split call."),
             (2, 4, "Whole ideas are found and read."),
             (3, 4, "Same question finds the same clause."),
             (3, 4, "Audience filters keep private chunks out."),
             (4, 4, "Ingestion is offline; search speed is similar."),
             (3, 3, "Embedding costs once per document, plus storage."),
             (2, 4, "You can test whether the right chunk is found."),
             (2, 4, "Chunk ids make answers traceable to a clause."),
             (3, 2, "A new embedding model means re-embedding everything.")],
    pitfalls=[("Fixed-size slicing", "Rules are cut in half and numbers separate from what they measure.", "split on headings, then on paragraphs."),
              ("Headingless chunks", "“30 days” matches nothing because it doesn't say what for.", "prefix document title and section heading."),
              ("Mixed embedding models", "Documents embedded with one model and questions with another land in different spaces.", "store the model name with the index and check it on every query."),
              ("Tables as flat text", "Rows are read as one long line and prices attach to the wrong product.", "turn each row into a sentence or a record with its column names.")],
    use=["Any retrieval over long or structured documents.",
         "Several document types with different shapes (FAQ, policy, product pages).",
         "Answers that must be filtered by audience, region or date."],
    skip=["A handful of short documents: put them all in the prompt.",
          "Structured data in a database: query it with a tool instead of embedding rows.",
          "Questions about exact codes and ids: add keyword search (see hybrid search)."],
    related=["<b>Retrieval-augmented generation</b>", "<b>Hybrid search &amp; reranking</b>", "<b>Eval sets</b>", "<b>Indexing</b> (Vol. 3)"],
    quiz=[("Why add the document title and heading to each chunk?", "So a chunk that says “30 days” also says what the 30 days is for, and matches the question."),
          ("What happens if questions and documents are embedded with different models?", "Their vectors live in different spaces, so distances mean nothing and search results are poor."),
          ("Where should you split first?", "On the document's own structure: headings, list items, FAQ entries."),
          ("Why store metadata with each chunk?", "To filter by audience, date or product, and to cite the source.")],
    quiz_sit=[("Product pages show specs in a table, and the assistant keeps giving the wrong capacity for the 1.7 litre kettle. What do you change?",
               "Stop flattening tables into one line: turn each row into a sentence or record that carries the product name and column names (“Kettle 1.7 L: capacity 1.7 litres, power 2,200 W”), then re-embed and add the failing questions to the eval set.")],
    try_it="Take one policy page and cut it three ways: every 200 characters, every heading, and every heading with the title prefixed. Write five questions about it and count how often the right chunk is the top hit for each way.",
    remember="One idea per <span class=\"hl\">index card</span>, with its heading written on it.",
    sources=["Chip Huyen, <i>AI Engineering</i> (2025), chapter on retrieval and chunking.",
             "Anthropic, “Introducing Contextual Retrieval” (2024), on prefixing context to chunks.",
             "Nils Reimers and Iryna Gurevych, “Sentence-BERT” (2019), on sentence embeddings.",
             "pgvector and Qdrant documentation, on filtered vector search."],
)

# ------------------------------------------------------------------ 03 Hybrid search and reranking
hy_problem = Doodle(760, 260, "Doodle of two searches failing on different questions. For the question 'order 9001 refund' the vector search returns general refund pages, because a number has no meaning to match. For the question 'can I send back something I don't like' the keyword search finds nothing, because the policy says 'change of mind' and not 'don't like'.",
                    "Meaning search misses exact codes. Keyword search misses other words for the same thing.")
hy_problem.box(20, 40, 340, 100, "vector search", "blue", sub="“order 9001 refund” → general refund pages", size=21, subsize=14)
hy_problem.note(190, 170, "numbers and codes mean nothing", "red")
hy_problem.box(400, 40, 340, 100, "keyword search", "y", sub="“something I don't like” → nothing", size=21, subsize=14)
hy_problem.note(570, 170, "policy says “change of mind”", "red")
hy_problem.note(380, 236, "each one is blind exactly where the other sees", "pen")

hy_analogy = Doodle(760, 250, "Doodle comparing a librarian and an index with a hiring panel. Two people each hand in their top picks from different lists; the panel merges the lists, then one expert interviews the top fifty candidates and picks the best five.",
                    "Two scouts bring their favourites. A specialist interviews the shortlist.")
hy_analogy.icon("directory", 40, 40, 1.2, fill="blue")
hy_analogy.note(80, 130, "scout A: meaning", "pen")
hy_analogy.icon("magnifier", 40, 150, 1.0, fill="y")
hy_analogy.note(80, 235, "scout B: exact words", "pen")
hy_analogy.arrow(150, 100, 290, 130)
hy_analogy.arrow(150, 190, 290, 150)
hy_analogy.box(296, 100, 150, 70, "merge lists", "green", sub="top 50", size=19, subsize=13)
hy_analogy.arrow(452, 135, 540, 135)
hy_analogy.icon("badge", 546, 100, 1.0, fill="y")
hy_analogy.note(640, 190, "interview, pick best 5", "green")

hy_how = Doodle(760, 280, "Hybrid search and reranking. The question goes to a keyword search (BM25) and a vector search in parallel, each returning 50 candidates. Reciprocal rank fusion merges the two lists into one. A reranker model reads the question with each of the top 50 candidates and scores them. The top 5 go to the prompt.",
                "Two searches in parallel, merge by rank, rerank the shortlist, keep five.")
hy_how.box(14, 100, 110, 60, "question", "blue", size=18)
hy_how.arrow(128, 118, 190, 70)
hy_how.arrow(128, 142, 190, 190)
hy_how.box(196, 40, 150, 60, "BM25", "y", sub="exact words · 50", size=19, subsize=13)
hy_how.box(196, 160, 150, 60, "vectors", "blue", sub="meaning · 50", size=19, subsize=13)
hy_how.arrow(352, 70, 410, 120)
hy_how.arrow(352, 190, 410, 140)
hy_how.box(416, 100, 120, 60, "fuse", "green", sub="rank fusion", size=19, subsize=13)
hy_how.arrow(542, 130, 584, 130)
hy_how.box(590, 90, 150, 80, "reranker", "pink", sub="scores 50 → keeps 5", size=19, subsize=13)
hy_how.note(380, 258, "cheap and wide first, slow and precise last", "pen")

HYB = dict(
    slug="hybrid-search-reranking",
    kicker="a.k.a. “two searches and a second opinion”",
    tldr="<b>Meaning search</b> (vectors) finds text that says the same thing in other words but is blind to exact codes. <b>Keyword search</b> (BM25) finds exact terms but not paraphrases. <b>Hybrid search</b> runs both and merges the lists. A <b>reranker</b> then reads the question together with each of the top 50 candidates and picks the best five. Cheap and wide first, slow and precise last.",
    chips=[("Family", "giving the model facts"), ("Lives in", "Elasticsearch, OpenSearch, Postgres (tsvector plus pgvector), Vespa"), ("Merge with", "reciprocal rank fusion (Cormack et al., 2009)"), ("Pairs with", "RAG, chunking, evals")],
    problem="""  <p class="lead">The assistant uses vector search only. <i>“What's happening with order 9001's refund?”</i> returns three general pages about refunds, because the number 9001 has <b>no meaning</b> to match. Then a customer asks <i>“can I send back something I just don't like?”</i> The policy says “change of mind”, and a pure keyword search finds <span class="hl-pink">nothing</span>.</p>
  <ul>
    <li><b>Vectors blur exact things</b>: part numbers, error codes, names and ids.</li>
    <li><b>Keywords miss paraphrases</b>: customers never use the policy's words.</li>
    <li><b>Top-1 is a gamble</b>: the best chunk is often at rank 4, and the prompt only has room for a few.</li>
  </ul>""",
    problem_figs=[hy_problem],
    analogy_side="scouts and a panel",
    analogy="""  <p>A talent show sends two <b>scouts</b>: one who spots people with the right style, one who checks the exact skills on the list. Each brings a shortlist. The organisers merge the two lists, and then a <b>specialist judge</b> interviews the top fifty, which would be far too slow for everyone who applied.</p>
  <ul>
    <li>Scouts are fast and sometimes wrong. The judge is slow and rarely wrong.</li>
    <li>A person on both lists is a good sign.</li>
  </ul>""",
    analogy_figs=[hy_analogy],
    map=[("Scout A (style)", "Vector search: nearest in meaning"),
         ("Scout B (exact skills)", "Keyword search (BM25): matching terms"),
         ("Merging two shortlists", "Reciprocal rank fusion: score = sum of 1 / (60 + rank) over the lists"),
         ("The specialist judge", "A reranker (cross-encoder) that reads question and chunk together"),
         ("Final five", "The chunks that go into the prompt")],
    how_side="two searches, fuse, rerank",
    how="""  <p>Send the query to both searches in parallel and take about 50 results from each. <b>Reciprocal rank fusion</b> adds <code>1 / (60 + rank)</code> for each list a chunk appears in, so chunks that rank well in both float to the top and the two score scales never need to be compared. A <b>reranker</b> then scores each of the top candidates against the question, and the best 3 to 8 go to the prompt.</p>""",
    how_figs=[hy_how],
    steps=[("Index twice", "One keyword index (BM25) and one vector index over the same chunks and ids."),
           ("Search both", "Run them in parallel; take 30 to 50 results from each."),
           ("Fuse by rank", "Reciprocal rank fusion needs no tuning and no score matching."),
           ("Rerank the shortlist", "Score the top 50 with a reranker model; keep the best 3 to 8."),
           ("Measure it", "Compare recall@5 for vector only, keyword only, hybrid and hybrid with rerank on your own questions."),
           ("Watch the delay", "A reranker adds tens to hundreds of milliseconds; cap the candidate count.")],
    vocab=[("BM25", "The standard keyword ranking: rare words matter more, repeated words matter less."),
           ("Reciprocal rank fusion", "Merging ranked lists by position instead of by score."),
           ("Reranker", "A model that reads question and passage together and gives a relevance score. Also called a cross-encoder."),
           ("Recall@k", "The share of questions for which the right chunk is among the top k results."),
           ("Query rewriting", "Rewriting or splitting the question before searching, for example to drop chit-chat."),
           ("Candidate set", "The wide first list that the reranker narrows down.")],
    code=dict(file="support/search.py", note="Python · generic helpers", src="""
def search(question: str, k: int = 5):
    kw = bm25.search(question, limit=50)                # exact words, ids, codes
    vec = index.search(embed(question), limit=50)       # meaning
    scores = {}
    for results in (kw, vec):                           # reciprocal rank fusion
        for rank, hit in enumerate(results):
            scores[hit.id] = scores.get(hit.id, 0) + 1 / (60 + rank)
    candidates = sorted(scores, key=scores.get, reverse=True)[:50]
    ranked = reranker.score(question, [store[i].text for i in candidates])
    return [store[i] for _, i in sorted(zip(ranked, candidates), reverse=True)[:k]]
"""),
    tools="tools: Elasticsearch/OpenSearch (BM25 + kNN), Postgres full-text + pgvector, Vespa, Weaviate hybrid; rerankers from Cohere, Voyage, Jina, or open BGE rerankers.",
    gains=["<b>Finds both kinds</b>: ids and codes as well as paraphrases.",
           "<b>Better top five</b>: the reranker fixes the order that matters most.",
           "<b>No score tuning</b>: rank fusion works without matching scales.",
           "<b>Measurable</b>: each stage's recall can be compared on your own questions."],
    losses=["<b>Two indexes</b> to build and keep in sync.",
            "<b>Extra delay</b> and a per-query reranker cost.",
            "<b>More moving parts</b> to explain when a result is wrong.",
            "<b>Reranker limits</b>: it only reorders what search already found."],
    baseline="Each line compares <b>vector search alone</b> to <b>hybrid search with a reranker</b>.",
    ratings=[(4, 2, "Two searches, a merge and a model."),
             (3, 5, "Right chunk found for ids and paraphrases."),
             (3, 4, "Rank fusion is stable; order is less random."),
             (3, 3, "Neutral."),
             (4, 3, "Parallel search is fast; reranking adds delay."),
             (4, 3, "A reranker call per question."),
             (2, 4, "Each stage can be scored on its own."),
             (3, 4, "You can see which list found what."),
             (3, 4, "Swap the reranker or add a third list.")],
    pitfalls=[("Hybrid without measuring", "Added because blog posts said so; nobody checks it helps.", "keep a set of real questions and compare recall@5 for each setup."),
              ("Reranking too many", "Scoring 500 candidates blows the delay budget.", "rerank 30 to 50 and cap the time."),
              ("Different ids in the two indexes", "The merge treats the same chunk as two.", "use one chunk id in both."),
              ("Filtering after ranking", "The top five are all in the wrong language and get dropped.", "apply filters inside both searches.")],
    use=["Questions mix natural language with ids, codes or names.",
         "Vector search alone returns near misses.",
         "The prompt has room for only a few chunks."],
    skip=["A small corpus where any search finds the answer.",
          "Real-time paths where a reranker's delay is too much; tune vector search instead.",
          "Structured lookups (“order 9001”): call a tool that queries the order table."],
    related=["<b>Retrieval-augmented generation</b>", "<b>Chunking &amp; embeddings</b>", "<b>Eval sets</b>", "<b>Indexing</b> (Vol. 3)"],
    quiz=[("Why can vector search miss “order 9001”?", "A number carries no meaning to match; exact-term search is needed for ids and codes."),
          ("How does reciprocal rank fusion merge two lists?", "Each chunk scores the sum of 1 / (60 + rank) over the lists it appears in."),
          ("What does a reranker do that search doesn't?", "It reads the question and the passage together and scores relevance, which is slower but more precise."),
          ("Why rerank only the top 50?", "Rerankers are slow and cost per pair; the wide cheap search narrows the list first.")],
    quiz_sit=[("After adding hybrid search, answers get better for product codes but slower by 400 ms. What do you do before removing it?",
               "Measure where the time goes: cut the reranker's candidates from 100 to 30, run both searches in parallel, and check recall@5 at each setting. Remove a stage only if the eval shows it adds little.")],
    try_it="Write 15 support questions: five with ids, five paraphrased, five ordinary. Run keyword, vector and hybrid search, and note the rank of the right chunk for each. Then add a reranker and see which questions move.",
    remember="Two <span class=\"hl\">scouts</span> bring shortlists. One specialist picks the final five.",
    sources=["Gordon Cormack, Charles Clarke and Stefan Büttcher, “Reciprocal Rank Fusion outperforms Condorcet and individual rank learning methods” (2009).",
             "Stephen Robertson and Hugo Zaragoza, “The Probabilistic Relevance Framework: BM25 and Beyond” (2009).",
             "Anthropic, “Introducing Contextual Retrieval” (2024), results for hybrid search and reranking.",
             "Elastic and Postgres documentation on hybrid search."],
)

# ------------------------------------------------------------------ 04 Context management
cm_problem = Doodle(760, 260, "Doodle of a long support chat. After 60 turns the prompt holds the whole chat, ten retrieved chunks from earlier questions, and tool output. The instructions at the top are far from the question, an old wrong answer is still in the history, and the model starts ignoring the middle. The bill grows with every turn.",
                    "Every turn the prompt grows. The model reads it all, and so do you, on the bill.")
cm_problem.box(20, 40, 720, 40, "instructions", "blue", size=17)
cm_problem.box(20, 84, 720, 36, "turns 1–20 (small talk, a wrong answer from turn 7)", "paper", size=14)
cm_problem.box(20, 124, 720, 36, "10 chunks from three earlier questions", "y", size=14)
cm_problem.box(20, 164, 720, 36, "turns 21–60, tool output (8,000 tokens of JSON)", "paper", size=14)
cm_problem.box(20, 204, 720, 36, "today's question", "pink", size=15)
cm_problem.note(380, 254, "cost and confusion both grow every turn", "red")

cm_analogy = Doodle(760, 250, "Doodle of a desk. A small desk holds only what is needed now: the open file, a sticky note of key facts, and a summary of earlier meetings. Old papers go in a drawer and can be fetched. A cluttered desk buries the paper that matters.",
                    "A small desk: what you need now, sticky notes for what must stay, a drawer for the rest.")
cm_analogy.icon("cabinet", 40, 40, 1.3, fill="blue")
cm_analogy.note(90, 150, "drawer: full history", "pen")
cm_analogy.box(240, 50, 230, 80, "sticky note", "y", sub="order 9001, kettle faulty", size=19, subsize=13)
cm_analogy.box(490, 50, 240, 80, "past meetings, summarised", "green", size=15)
cm_analogy.box(250, 150, 470, 60, "open file: what the customer just asked", "pink", size=19)
cm_analogy.note(380, 238, "fetch from the drawer only when needed", "pen")

cm_how = Doodle(760, 290, "Context management. Each turn the prompt is rebuilt from fixed parts: instructions and pinned facts at the top, a rolling summary of old turns, the last few turns verbatim, retrieved chunks for this question, and the question at the end. Tool output is trimmed before it enters. The full history stays in storage.",
                "Rebuild the prompt each turn from a budget, not by appending forever.")
cm_how.box(30, 20, 400, 36, "1 instructions + pinned facts (stable)", "blue", size=16)
cm_how.box(30, 62, 400, 36, "2 rolling summary of old turns", "green", size=16)
cm_how.box(30, 104, 400, 36, "3 last 6 turns, word for word", "y", size=16)
cm_how.box(30, 146, 400, 36, "4 chunks for this question (top 5)", "paper", size=16)
cm_how.box(30, 188, 400, 36, "5 the question", "pink", size=16)
cm_how.db(580, 60, "full history", w=120)
cm_how.arrow(520, 90, 436, 82, label="summarise", lx=540, ly=150)
cm_how.arrow(520, 130, 436, 122, label="last 6", lx=470, ly=170)
cm_how.note(560, 220, "budget: 6,000 tokens", "pen")
cm_how.note(380, 270, "the order matters: stable parts first, question last", "green")

CM = dict(
    slug="context-management",
    kicker="a.k.a. “what goes in the window this turn”",
    tldr="A model sees only what is in its <b>context window</b>, and more is not better: long prompts cost more, slow the answer, and make the model miss things in the middle. <b>Context management</b> rebuilds the prompt each turn from a budget: stable instructions first, pinned facts, a summary of old turns, the last few turns verbatim, this question's chunks, then the question. The full history stays in storage.",
    chips=[("Family", "giving the model facts"), ("Also called", "context engineering"), ("Pairs with", "RAG, prompt caching, agent loop"), ("Watch", "tokens per turn, not per chat")],
    problem="""  <p class="lead">A customer chats with the assistant for an hour. Sixty turns in, every call carries the whole conversation, ten chunks left over from earlier questions, and 8,000 tokens of order JSON from a tool. The instructions are now a long way from the question. An <span class="hl-pink">old wrong answer from turn 7</span> is still in there, and the model repeats it.</p>
  <ul>
    <li><b>Cost grows every turn</b>: each call pays for the whole history again.</li>
    <li><b>Quality drops</b>: models use the start and end of a long prompt better than the middle (Liu et al., 2023).</li>
    <li><b>Mistakes persist</b>: whatever sits in the history can be quoted back.</li>
  </ul>""",
    problem_figs=[cm_problem],
    analogy_side="a small desk",
    analogy="""  <p>A good agent keeps a <b>small desk</b>: the open file, a sticky note with the facts that must not be forgotten, and a short summary of earlier meetings. Everything else is in the drawer, and gets fetched when a question needs it. A desk piled with every paper ever seen buries the one that matters.</p>
  <ul>
    <li>Summaries lose detail, so keep the drawer: never throw the original away.</li>
    <li>The sticky note is short on purpose.</li>
  </ul>""",
    analogy_figs=[cm_analogy],
    map=[("The desk", "The context window for this call"),
         ("The sticky note", "Pinned facts: customer, order, what was decided"),
         ("Summary of past meetings", "A rolling summary of old turns"),
         ("The open file", "The last few turns, word for word, and this question's chunks"),
         ("The drawer", "The full history in storage, searchable if needed")],
    how_side="rebuild the prompt from a budget",
    how="""  <p>Give each part of the prompt a <b>token budget</b> and build it fresh every turn. Pin the facts that must survive (who, which order, what was promised). Summarise turns older than the last few, and re-summarise when the summary itself grows. Trim tool output to the fields the model needs. Retrieve chunks for <b>this</b> question only. Keep the stable parts first so a cache can reuse them.</p>""",
    how_figs=[cm_how],
    steps=[("Set a budget", "For example 6,000 tokens: 500 instructions, 300 pinned, 600 summary, 2,000 recent turns, 2,500 chunks."),
           ("Pin what must not be lost", "Extract facts (order id, issue, promises) into a short block updated each turn."),
           ("Summarise old turns", "When turns pass the window, fold them into the summary and keep the originals in storage."),
           ("Trim tool output", "Return the three fields needed, not the whole JSON."),
           ("Retrieve per question", "Drop last turn's chunks; fetch new ones."),
           ("Order the parts", "Stable first, volatile last, question at the end.")],
    vocab=[("Context window", "The most tokens a model can read in one call, input and output together."),
           ("Token", "A piece of text the model reads: roughly three-quarters of an English word."),
           ("Rolling summary", "A short summary of old turns, rewritten as the chat grows."),
           ("Pinned facts", "A small block of facts that is kept in every call."),
           ("Context rot", "Answers getting worse as the prompt gets longer and noisier."),
           ("Compaction", "Replacing a long history with a shorter version of it.")],
    code=dict(file="support/context.py", note="Python · generic helpers", src="""
BUDGET = {"summary": 600, "recent": 2000, "chunks": 2500}

def build_prompt(session, question):
    recent = session.turns[-6:]                       # last 6 turns, word for word
    if len(session.turns) > 6:
        session.summary = summarise(session.summary, session.turns[:-6])   # fold old turns in
    chunks = search(question, k=5)                    # only for THIS question
    return [
        system(INSTRUCTIONS),                         # stable parts first
        system("Facts so far: " + session.pinned),
        system("Earlier in this chat: " + clip(session.summary, BUDGET["summary"])),
        *clip_turns(recent, BUDGET["recent"]),
        user(render(chunks, BUDGET["chunks"]) + "\\n\\n" + question),
    ]
"""),
    tools="tools: LangGraph memory, LlamaIndex memory, Mem0, provider features for context editing and compaction; or a function like the one above.",
    gains=["<b>Flat cost per turn</b>: a long chat costs like a short one.",
           "<b>Better answers</b>: less noise, and the instructions stay near the question.",
           "<b>Mistakes can be dropped</b>: a wrong turn doesn't haunt the rest of the chat.",
           "<b>Cache-friendly</b>: stable parts first means repeat calls are cheaper."],
    losses=["<b>Summaries lose detail</b> and can add errors of their own.",
            "<b>More code</b>: a budget, a summariser and a fact extractor to maintain.",
            "<b>Extra model calls</b> to summarise.",
            "<b>Hard to debug</b>: what the model saw is now built on the fly."],
    baseline="Each line compares <b>appending every turn to one growing prompt</b> to <b>rebuilding the prompt from a budget each turn</b>.",
    ratings=[(5, 3, "A builder with parts and budgets."),
             (2, 4, "Less noise, instructions near the question."),
             (2, 4, "The same parts in the same order."),
             (3, 4, "Old mistakes and injected text can be dropped."),
             (2, 4, "Shorter prompts are read faster."),
             (1, 4, "Cost stops growing with chat length."),
             (2, 3, "You can replay a prompt, but summaries add a variable."),
             (2, 4, "Log the built prompt per turn."),
             (2, 3, "Budgets change in one place.")],
    pitfalls=[("Summary drift", "Summaries of summaries slowly lose the order number.", "pin hard facts separately and never summarise them."),
              ("Throwing away the history", "A later question needs a detail that was summarised away.", "keep the full log and let a tool search it."),
              ("Huge tool output", "One call returns 40,000 tokens of JSON that stay in the chat.", "trim at the tool boundary."),
              ("Question buried in the middle", "The user's question sits between 20 chunks.", "put the question last and the chunks few.")],
    use=["Chats or agent runs longer than a handful of turns.",
         "Tools that return a lot of data.",
         "Cost or delay climbs with conversation length."],
    skip=["Single-shot calls: there is no history to manage.",
          "Short chats that fit comfortably: the extra code isn't worth it yet.",
          "Tasks where every earlier detail matters word for word, such as reviewing a contract: use a long window and caching."],
    related=["<b>Retrieval-augmented generation</b>", "<b>Prompt caching</b>", "<b>The agent loop</b>", "<b>Tracing &amp; observability</b>"],
    quiz=[("Why does a longer prompt not always give better answers?", "It costs more, is slower, and models use the middle of a long prompt worse than its start and end."),
          ("What belongs in pinned facts?", "Small facts that must survive every turn: the customer, the order id, what was promised."),
          ("Why keep the full history after summarising?", "Summaries lose detail; the original can be searched when a later question needs it."),
          ("Where should the question go in the prompt?", "At the end, after the stable parts and the chunks.")],
    quiz_sit=[("After 40 turns the assistant starts offering a refund the customer was told was not allowed on turn 3. What do you check?",
               "Whether the refusal survived: it was probably summarised away or dropped. Pin decisions and promises in the facts block, rebuild the prompt, and add this conversation to the eval set as a regression test.")],
    try_it="Take a chat transcript of 40 turns. Count tokens per call if you appended everything, then build the prompt with a 3,000-token budget (pinned facts, summary, last 6 turns). Compare the two answers to the final question.",
    remember="Keep a <span class=\"hl\">small desk</span>. The drawer has the rest.",
    sources=["Nelson Liu et al., “Lost in the Middle: How Language Models Use Long Contexts” (2023).",
             "Anthropic, “Effective context engineering for AI agents” (2025).",
             "Chip Huyen, <i>AI Engineering</i> (2025), on context length and memory.",
             "LangGraph and LlamaIndex documentation on memory."],
)

NOTES = [RAG, CHUNK, HYB, CM]
