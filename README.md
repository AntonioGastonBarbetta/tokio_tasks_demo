# 🚀 Tokio Tasks Demo — Concurrent Async Execution in Rust

## 📌 Overview

This project is a small Rust demo that uses the Tokio runtime to execute multiple asynchronous tasks concurrently.
Each task simulates work by waiting for a different amount of time before printing a completion message.

The goal is to provide a clear and minimal example of asynchronous concurrency in Rust, while keeping the project beginner-friendly and easy to explore.

## 🎯 Motivation

I created this demo to continue practicing and improving in these areas:

- Running concurrent async tasks using Tokio
- Understanding task scheduling with non-blocking delays
- Writing clean, readable, and well-structured Rust code
- Providing a simple example that can be expanded with more advanced patterns later

Although minimal, this project reflects the coding style I try to maintain: focused, intentional, and easy to understand.

## 🧠 Concepts Demonstrated

| Concept            | Description                        |
|--------------------|------------------------------------|
| `tokio::spawn`     | Launching concurrent async tasks   |
| `tokio::time::sleep` | Non-blocking async delays         |
| Concurrency        | Multiple tasks running simultaneously |
| Task coordination  | Timed tasks completing independently |
| Project setup      | Simple and easy-to-run Rust + Tokio structure |

## 🛠 Code Snapshot (Main Logic)

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let task1 = tokio::spawn(async {
        sleep(Duration::from_secs(3)).await;
        println!("Task 1 completed after 3 seconds");
    });

    let task2 = tokio::spawn(async {
        sleep(Duration::from_secs(2)).await;
        println!("Task 2 completed after 2 seconds");
    });

    let task3 = tokio::spawn(async {
        sleep(Duration::from_secs(1)).await;
        println!("Task 3 completed after 1 second");
    });

    // Wait for all tasks to complete
    let _ = tokio::join!(task1, task2, task3);
}
```

## ▶️ Running the Project

```bash
git clone https://github.com/<your-username>/tokio_tasks_demo
cd tokio_tasks_demo
cargo run
```

## ✅ Expected Output

```
Task 3 completed after 1 second
Task 2 completed after 2 seconds
Task 1 completed after 3 seconds
```

## 🙋‍♂️ About Me

I'm a full stack developer from Argentina with strong experience in backend and systems development.
Rust is one of the languages I use to build reliable, concurrent, and performance-oriented software.
I create small focused projects like this one to demonstrate specific Rust concepts with clarity and practical examples.

## 🤝 Let's Connect

- 🌐 **GitHub**: [https://github.com/<your-username>](https://github.com/<your-username>)
- 💼 **LinkedIn**: [https://www.linkedin.com/in/<your-username>](https://www.linkedin.com/in/<your-username>)
- ✉️ **Email**: <your-email>

## 📎 README Summary

This repository contains a small Rust project demonstrating concurrent async task execution using Tokio.
It showcases `tokio::spawn`, non-blocking delays, and how tasks complete independently based on timing.