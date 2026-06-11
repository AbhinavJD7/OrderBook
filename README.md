# Rust Async Orderbook Engine

This project is a core orderbook matching engine written in Rust. It was built to learn and demonstrate advanced Rust concurrency patterns, specifically focusing on the **Actor Model** using Tokio.

## Problem Statement

The goal of this assignment is to build an orderbook for a single market that can safely handle concurrent requests (such as incoming HTTP API calls). 

**Key Requirements:**
* The user balances and the orderbook must be stored in a **separate thread** (or async task).
* Communication between the request handlers and the orderbook must be thread-safe.
* Orders must be efficiently sorted to always match the highest Bid and lowest Ask.

## Core Concepts Learned & Implemented

1. **`BTreeMap` (Data Structure):** Used to store the Bids and Asks. Unlike a standard `HashMap`, a `BTreeMap` keeps its keys sorted. This allows us to instantly find the highest Bid and lowest Ask in `O(1)` or `O(log n)` time, which is critical for a performant exchange.
2. **Actor Pattern:** Instead of sharing state using `Arc<Mutex<State>>` (which forces threads to wait on locks), we encapsulate the `Orderbook` inside a single infinite loop (the "Engine").
3. **`tokio::sync::mpsc` (Multi-Producer, Single-Consumer):** The channel used to send commands from the HTTP handlers to the Engine. Many API requests can send messages into the channel simultaneously without data races.
4. **`tokio::sync::oneshot`:** Used as a "return envelope." When the API sends a command to the Engine through the `mpsc` channel, it attaches a `oneshot::Sender`. Once the Engine processes the order, it shoots the result back through the `oneshot` channel to the specific API handler that requested it.

## Solution Architecture

1. **The API Layer (`main` simulation):** Acts as the concurrent frontend. It creates `oneshot` channels and sends `Command` enums to the background engine.
2. **The Message Protocol (`Command`):** An enum defining the operations the engine supports (e.g., `CreateLimitOrder`, `GetOrderBook`).
3. **The Engine (`run_engine`):** A Tokio background task that owns the `Orderbook`. It sequentially pulls messages from the `mpsc` receiver, applies the BTreeMap logic, and replies via the provided `oneshot` sender.

## How to Run

```bash
cargo run
```

You should see the mock API sending an order, the engine processing it, and returning the updated state of the BTreeMap.
