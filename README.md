# Opera GX Control Clone (Rust)

A simple CLI tool written in Rust that mimics Opera GX's "GX Control" features. It monitors system resources and manages processes when a game is detected.

## Features

-   **Game Detection**: Automatically detects when games (e.g., `steam.exe`, `csgo.exe`) are running.
-   **Resource Monitoring**: Alerts if RAM usage exceeds 90%.
-   **Bloat Control**: Automatically lowers the priority of specified "bloat" processes (e.g., `notepad.exe`, `calculator.exe`) to "Idle" when a game is active.

## Prerequisites

-   Rust and Cargo installed.

## Usage

1.  Clone the repository.
2.  Run `cargo run`.
3.  The tool will run in the background and print logs to the console.

## Configuration

Edit `src/main.rs` to modify the list of `game_executables` and `bloat_processes`.
