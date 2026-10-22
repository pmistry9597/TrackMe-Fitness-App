# TrackMe Fitness

**A cross-platform, offline-first workout tracker with a Rust backend: Tauri + React on the client, Axum + Postgres on the server, and a custom background sync engine tying them together.**

> Built solo as a deliberate deep dive into async Rust, the Tauri ecosystem, and designing a real client/server system end to end. Desktop and phone builds share one codebase and stay in sync.

<!-- SCREENSHOT: Hero image. Main dashboard or workout log, ideally a desktop and phone view side by side -->
![TrackMe Fitness hero](./docs/screenshots/hero.png)

---

## Table of Contents

1. [Why I Built This](#why-i-built-this)
2. [What It Does](#what-it-does)
3. [Highlights](#highlights)
4. [Architecture](#architecture)
5. [Tech Stack](#tech-stack)
6. [Deep Dives](#deep-dives)
7. [Screenshots](#screenshots)
8. [Timeline and Decision Log](#timeline-and-decision-log)
9. [How I Used AI](#how-i-used-ai)
10. [What I Learned](#what-i-learned)
11. [What I'd Do Differently](#what-id-do-differently)
12. [Future Work](#future-work)

---

## Why I Built This

### The problem

Most fitness apps treat running and strength training as separate worlds. I wanted **one unified tracker for both lifting and running**, so that historical effort and recent training load live in the same place. The goal is to make it possible to plan sensibly and avoid the overtraining that leads to injuries.

### The engineering motivation

My previous large Rust project was a ray tracer. It was an excellent project, but it had a single, purely computational goal: render an image from a mathematically precise, physics-based algorithm. I wanted the opposite kind of challenge: a **long-lived, stateful, networked system** with users, persistence, auth, and failure modes that only show up in real deployments. Essentially, have a bunch of moving parts working together in synchrony rather than a singular purpose.

Specifically, I wanted to:

- **Build almost the entire stack in Rust**, from the UI's native layer through the REST API.
- **Go deep on async Rust**, a notoriously challenging style of programming and one that is directly applicable to the areas I care about most: efficient services and embedded systems.
- **Learn Tauri** and combine Rust's strengths with the flexibility of a webview-based interface - I already understand React + TypeScript and I didn't want to waste time learning a whole new frontend methodology.

---

## What It Does

- **Log lifting sessions and runs** in a single unified app
- **Works offline.** All data lives in a local SQLite database, so the app is fully usable with no connection
- **Syncs automatically in the background** to a central Postgres database via a REST API
- **Multi-device.** Log in on a phone and see the same data as on the desktop; edits on one device propagate to the other
- **Secure authentication** with hashed credentials and JWT-based sessions
- **Clean sign-out** that wipes local user data and returns the app to a login state

<!-- SCREENSHOT: Login screen -->
![Login](./docs/screenshots/login.png)

<!-- SCREENSHOT: Adding a lifting session -->
![Adding a lift](./docs/screenshots/add-lift.png)

<!-- SCREENSHOT: Adding a run -->
![Adding a run](./docs/screenshots/add-run.png)

---

## Highlights

The parts I'm proudest of, and the ones that best show how I think about systems:

| Area | What I built |
|---|---|
| **Offline-first sync engine** | A background worker pushes batched local changes and pulls server state, with per-row success/failure reporting so one bad row never fails a whole batch |
| **Production deployment** | Axum backend deployed to Render on a custom subdomain, with phone and desktop builds both talking to it |
| **Deliberate sequencing** | Complexity added in stages (see the [decision log](#timeline-and-decision-log)): simple full-table sync first, auth layered on after sync was proven |
| **Concurrency safety** | Sync cycles are guarded by an atomic flag with an RAII `Drop` guard, so overlapping syncs are impossible and a panic can never leave the guard stuck |
| **Startup coordination** | App initialization is modeled as an explicit `InitStage` state machine broadcast over `tokio::sync::watch` channels |
| **Responsive sync** | Writes trigger an immediate sync via `tokio::sync::Notify`, and the UI waits on a cycle-completed signal before showing fresh data |
| **Security** | Argon2 password hashing, constant-work login (dummy-hash verification for unknown users), identical errors for bad username vs. bad password, JWT-derived identity on every endpoint |
| **Data isolation** | `user_id` is taken only from the verified JWT, never from request payloads. Every endpoint filters by it, and foreign keys cascade on delete |

---

## Architecture

```mermaid
flowchart LR
    subgraph Client["Client (Tauri app: desktop + mobile)"]
        UI["React + MUI UI (webview)"]
        CMD["Rust Tauri commands (all HTTP logic lives here)"]
        DB[("SQLite (local, offline-first)")]
        W["Background sync worker (tokio interval + Notify)"]
        UI <-->|invoke| CMD
        CMD <--> DB
        W <--> DB
        W --> CMD
    end

    subgraph Server["Server (Rust)"]
        AX["Axum REST API (Tower: CORS, tracing)"]
        AUTH["JWT extractor + Argon2 login"]
        PG[("Postgres (sqlx)")]
        AX --- AUTH
        AX <--> PG
    end

    CMD <-->|"HTTPS: /auth/login, /sync/push, pull"| AX
```

<!-- IMAGE: If the Mermaid diagram above doesn't render on your site, export it as a PNG/SVG, then uncomment the line below
![Architecture diagram](./docs/diagrams/architecture.png)
-->

**Key idea:** the webview never talks to the network. The UI only invokes Rust commands, and Rust owns all HTTP, token handling, and sync. That keeps the security-sensitive logic in typed, testable Rust rather than scattered through frontend code.

### Sync flow

```mermaid
sequenceDiagram
    participant U as UI
    participant L as Local SQLite
    participant W as Sync Worker
    participant S as Axum API
    participant P as Postgres

    U->>L: Write (row marked pending / pending_delete)
    U->>W: Notify (sync now)
    W->>S: POST /api/v1/sync/push (batched changes)
    S->>P: Upsert scoped by JWT user_id
    S-->>W: Per-row success / failure
    W->>L: Mark rows synced
    W->>S: Pull latest state
    S-->>W: Full-table response
    W->>L: Apply remote state
    W-->>U: Cycle-completed signal, UI refreshes
```

---

## Tech Stack

**Client**
- Tauri (desktop and mobile builds), Rust backend layer
- React + TypeScript + MUI
- SQLite via `sqlx`

**Server**
- Rust, Axum, Tokio
- Postgres via `sqlx`
- Tower middleware (`CorsLayer`, `TraceLayer`)
- `argon2` for password hashing, JWT for sessions
- Error handling split by purpose: `thiserror` for request-handling errors mapped to HTTP responses, `anyhow` for startup and pre-server failures

**Infrastructure**
- Docker Compose for local Postgres, with the Axum server running natively during development
- Render for the deployed backend

---

## Deep Dives

### 1. Offline-first sync

Every local row carries a `sync_status` column constrained to `synced`, `pending`, or `pending_delete`, enforced with a SQL `CHECK`. The soft-delete state means deletions can be pushed to the server before the row is removed locally.

Local changes go to the server in a **single batched endpoint** (`POST /api/v1/sync/push`) that returns **per-row results**. This avoids chatty per-record requests and lets the client mark exactly which rows succeeded.

### 2. Async Rust concurrency, done carefully

- The background worker runs on `tauri::async_runtime::spawn` with a `tokio::time::interval`.
- Overlap is prevented with an `AtomicBool` using `.swap()`, wrapped in an **RAII `Drop` guard** so the flag is released even if the cycle panics.
- App startup state is an `InitStage` enum shared via `tokio::sync::watch`. Only the `Receiver` is stored in app state and cloned per consumer, so nothing outside the owner can mutate it.
- A `tokio::sync::Notify` triggers an immediate sync after local writes. A second notification, fired from a `Drop` guard, signals that a cycle completed, so the UI can wait for exactly one fresh sync cycle before rendering.

### 3. Authentication and data isolation

- Passwords are hashed with **Argon2**.
- Login verifies against a **dummy hash when the username doesn't exist**, so every attempt does comparable work, and bad usernames and bad passwords return **identical errors**. This avoids leaking which usernames exist.
- JWTs use a symmetric key, which is appropriate because one backend both issues and validates them. A **custom Axum extractor** applies to every protected endpoint and exposes the `user_id` (UUID) claim.
- **`user_id` always comes from the token, never from the request body**, and every SQL-touching endpoint filters by it. The sync upsert's conflict clause is also scoped by `user_id`.
- Every user-owned table has `FOREIGN KEY ("user_id") REFERENCES "user_auth"("id") ON DELETE CASCADE`.
- The client never stores the username or password. A token is fetched on demand at login.

### 4. Auditability over convention

Response structs live next to their handlers instead of in a central `models/` directory. That way, anyone reviewing an endpoint can see directly whether it could expose a sensitive field (like a password hash). It's a deliberate trade of convention for local, reviewable code.

---

## Screenshots

<!-- SCREENSHOT: Workout history / list view -->
![History](./docs/screenshots/history.png)

<!-- SCREENSHOT: Phone build showing the same data as desktop -->
![Mobile build](./docs/screenshots/mobile.png)

<!-- SCREENSHOT: Sync in action, e.g. an edit on phone appearing on desktop (side by side or short GIF) -->
![Cross-device sync](./docs/screenshots/sync.gif)

<!-- SCREENSHOT: Backend running or deployed, e.g. a request log or the deployed subdomain responding -->
![Backend](./docs/screenshots/backend.png)

---

## Timeline and Decision Log

**Started:** March 24, 2026  **Completed:** October 2, 2026

The project followed one principle throughout: **isolate variables.** Get the simple version working, prove it, then layer on the next piece of complexity. Each stage below was deliberately scoped so that a failure could only have one cause.

<!-- Optionally add month labels to each phase for your site, e.g. "Phase 1 (March to April)" -->

| Phase | What I did | Why |
|---|---|---|
| **1. Client prototype** | Explored the app interface and Rust/Tauri features, and how the app should represent and store workout data, iterating until the design settled | Settle the shape of the app and its data *before* committing to a storage layer. This was the longest phase of the project, and most of that time went into iterating on how the UI should look and feel, a process made slower by a heavier-than-needed frontend stack (see [What I'd Do Differently](#what-id-do-differently)). The rest went into working out how to model and store data in Rust and learning Rust features I hadn't used before |
| **2. Local persistence** | Added a local SQLite database once the design settled, with the core lifting and running data model | Prove the client works completely offline before any networking exists |
| **3. Backend and sync, no auth** | Axum + sqlx + Postgres API, batched push endpoint, background sync worker, full-table pulls | Get sync working on its own. Full-table pulls are simple and correct, which removes variables while integrating |
| **4. Local integration testing** | Ran the app against a Postgres container via Docker Compose, with the server running natively | Fast iteration loop and easy inspection before any hosting complexity |
| **5. Temporary auth** | JWT extractor on every endpoint and a test-only token endpoint, tested by swapping `user_id` on the client | Prove that isolation works across users *before* building real credentials |
| **6. Real login** | Login UI, Argon2-backed `/api/v1/auth/login`, seeded demo accounts, removed the temporary token endpoint | Replace scaffolding with the real system once the plumbing was trusted |
| **7. Sign-out and polish** | Sign-out that wipes local data, immediate-sync trigger, cycle-completed signaling | Make the full login/sync/logout lifecycle feel solid |
| **8. Mobile and deployment** | Phone build running against the backend, backend deployed on Render under a custom subdomain, multi-account testing | Confirm the architecture holds up on a real device and a real host |

### Scope decisions I made on purpose

- **Full-table sync before hash-based diffing.** Reduces variables during integration. Diffing is a documented upgrade path, not a missing feature.
- **No token persistence and no registration endpoint.** Demo accounts are inserted directly into the database. Not needed to demonstrate the architecture.
- **No profile or customization screens.** Not worth the time relative to the engineering goals of the project.
- **Right-sized security hardening.** Core isolation (JWT-derived identity, scoped queries and upserts, cascading foreign keys) is in place. I deliberately stopped short of exhaustive cross-user hardening to keep the project focused and demonstrable.
- **Postgres tables recreated rather than migrated.** With no production data, rebuilding from scratch with proper foreign keys was cleaner than altering.

---

## How I Used AI

I used AI on this project, and I used it deliberately. The goal here was to **learn Rust async, Tauri, and client/server sync patterns by building them myself**, so I set a rule for how AI could and couldn't be involved.

### What I used AI for

- **High-level planning and design discussion.** Weighing options for sync strategy, auth design, and concurrency primitives, and pressure-testing trade-offs before committing. It worked as a sounding board, not a decision-maker.
- **Navigating documentation.** Instead of reading through large crate and framework docs to find the one relevant API, I could ask targeted questions and get pointed to the right place quickly.

### What I did myself

- **Wrote almost all of the code directly.** The sync worker, the guard types, the Axum handlers, the auth flow, the schema, and the Tauri commands were all written by hand. I did not use AI to generate the implementation.
- **Made the decisions.** Every call in the [decision log](#timeline-and-decision-log) was mine, and I pushed back when a suggestion didn't fit my actual constraints. For example, I rejected the conventional `models/` layout in favor of keeping response structs next to their handlers so sensitive fields are auditable at a glance.
- **Debugged and tested it.** I verified cross-user isolation by swapping identities and confirming each user only saw their own entries, then tested multiple accounts against the deployed backend and the phone build.

### Why I drew the line there

If AI writes the code, I learn what the AI knows, not what I need to know. Writing it myself is what built real understanding of things like why a `Drop` guard makes a sync flag panic-safe, or when `watch` is the right channel versus `Notify`. Using AI for planning and docs sped me up without taking away the part that teaches.

### How I'd work differently on a team

On a project like this, where the goal is skill-building, I chose to limit AI's role. In a professional setting, the goal is different: shipping quickly and reliably. There I would **use AI for most of the direct code generation** to raise development velocity.

What stays the same is **ownership**. I would still:

- Understand the code and the design decisions well enough to defend them in review
- Stay an active participant in architecture and trade-off calls, not a passive approver of generated output
- Catch problems in generated code (concurrency bugs, security gaps, wrong assumptions) because I know how those systems fail

This project is where I built that foundation. Reviewing and steering AI-written code well requires the same understanding as writing it, and I built that by writing this one myself.

---

## What I Learned

- **Async Rust in a real application.** Cancellation, shared state, guard types, and channel selection (`watch` vs. `Notify` vs. atomics) are very different from toy examples.
- **Rust is a viable end-to-end web stack.** For someone proficient in Rust async, the ecosystem (Axum, sqlx, Tower) closes most of the shipping-speed gap with TypeScript.
- **Designing for failure.** Per-row sync results, panic-safe guards, and constant-work login all came from asking "what happens when this goes wrong?"
- **Sequencing is a skill.** Deferring complexity on purpose made every integration step debuggable.

---

## What I'd Do Differently

Looking back, three decisions stand out. Writing them down is part of the point: they're the lessons I'd carry into the next project.

### 1. Choose a lighter frontend stack (my biggest regret)

I built the UI with React, MUI, and Next.js. It was familiar, but it was heavier than this app needed, and it made prototyping slower and more cumbersome than it should have been. The UI wasn't where I wanted to spend my learning time, yet it's where I felt the cost most: much of the [client prototype phase](#timeline-and-decision-log) went into iterating on how the interface looked, and the stack made each iteration slower than it needed to be. A lighter-weight UI framework built for fast prototyping would have been the better fit. I'd pick the frontend for iteration speed first and familiarity second.

### 2. Use finer-grained state locking on the client

The client's shared app state sits behind a single `std` mutex, so any worker that touches state has to hold the lock for *all* of it. That limits parallelism. In practice this is a user-facing app with very little compute, so the real-world impact is close to zero, and I judged it an acceptable trade-off for simplicity. In a system with heavier workloads, I'd split the state into independently locked pieces or use interior mutability on the individual fields.

### 3. Design for async from the start

I didn't plan up front around the rule that a `std` mutex guard shouldn't be held across an `.await`. Retrofitting that meant working through the compiler's constraints after the fact, which was far more painful than designing for it from day one. If I started again, I'd structure shared state with async in mind from the first line, instead of adapting synchronous-style code later.

<!-- CONFIRM before publishing: your notes say "i think i used tokio::block_on if the refactor would have taken too long". If that's accurate, consider adding: "In places where a full refactor would have cost too much time, I fell back on `tokio::block_on`, which worked but is a trade-off I'd rather have designed away." -->

---

## Future Work

- **User registration system.** Right now demo accounts are inserted directly into the database. A proper registration flow (validation, duplicate handling, secure credential creation) is the natural next step toward a real product.
- **More robust statistics tracking.** Deeper analysis of training history and recent load, building toward the original goal of planning around historical effort and avoiding overtraining.
- **Hash-based sync diffing.** Per-bucket hashing of `(id, updated_at)` pairs rather than full row content, potentially evolving into a hierarchical (Merkle-style) comparison, so the client only pulls what changed.
- **Hash verification in sync responses**, reusing the same hashing infrastructure.
- **Integration test suite** for the API and sync paths.

---

*The source repository is private; screenshots and demos are provided here in place of public code.*
