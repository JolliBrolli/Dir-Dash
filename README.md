# Dir-Dash ⚡
![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Language: Rust](https://img.shields.io/badge/Language-Rust-orange.svg)

**The sub-microsecond file orchestrator for Linux.**

Dir-Dash is a high-performance filesystem indexer built to replace slow directory walking with near-instant lookups. While standard launchers take 100ms+ to "cold start," Dir-Dash aims to provide a "teleportation" experience, locating any file in your home directory in **nanoseconds**.

---

## 🎯 The Goal
The mission of **Dir-Dash** is to eliminate "search lag." 

Most file finders scan the disk on every query, breaking the flow of a power user. By utilizing a pre-calculated binary index and $O(1)$ HashMap logic, Dir-Dash achieves lookup speeds that are physically faster than your monitor can refresh.

> **Status:** This is my first-ever programming project! It's currently in "Active Alpha"—unstable enough to use daily, but undergoing heavy performance optimization and will be stable soon :).

---

## 🚀 Performance Benchmarks
Tested on a high-end Linux machine with ~32,000 files:

| Metric | Time | Speed |
| :--- | :--- | :--- |
| **Search Latency** | **2.06µs** | $O(1)$ |
| **Startup (Thaw)** | **84ms** | Deserialization speed |
| **Full System Scan** | **~1.9s** | Disk-bound (WalkDir) |

---

## 🛠️ Tech Stack
* **Language:** [Rust](https://www.rust-lang.org/) 🦀
* **Serialization:** `bincode` for binary index caching.
* **Walking:** `WalkDir` for rapid filesystem traversal.
* **Storage:** `HashMap<String, Vec<String>>` for constant-time lookups.

---

## 🗺️ Roadmap
- [x] **v0.1.0:** Initial HashMap-based binary cache (Current).
- [ ] **v0.2.0:** **The Mmap Era** — Implementing `memmap2` for 0ms startup times.
- [ ] **Daemon Mode:** Background process to keep the index "hot" in RAM.
- [ ] **TUI Interface:** A custom search bar built with `ratatui`.

---

## 💻 Installation & Usage

### Prerequisites
* Rust (Cargo) installed.
* Linux (Developed and tested on Arch).

### Quick Start
```bash
# Clone the repo
git clone [https://github.com/JolliBrolli/Dir-Dash.git](https://github.com/JolliBrolli/Dir-Dash.git)
cd Dir-Dash

# Build for release (crucial for microsecond speeds!)
cargo build --release

# Run the app
./target/release/dir-dash
