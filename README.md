# NebulaLedger

NebulaLedger is a single-developer web3 mint tracking helper that feels like a solo weekend build. It keeps a lightweight ledger of NFT drops and mint events across multiple chains so I can recall which mints I followed, the gas patterns, and quick links to the metadata.

## What it is
- A CLI-first utility to capture mint stats, highlight unusual gas spikes, and remember the feeling of each drop with short notes.
- Intended for personal use, so it keeps storage local, logs everything in a human-friendly log file, and can export a preview for sharing on a blog post.
- Built with Rust to keep the runtime lean and the experience snappy.
  - Out of the box it tracks Ethereum, Polygon, and Solana mints, but the ledger is free-form so I can add other chains later.

## Outline
1. Track mints by network (Ethereum, Polygon, and Solana) and log them in a structured `events.json` file.
2. Offer commands for viewing the recent ledger, filtering by network, and attaching a quick journal entry.
3. Provide helpers to summarize weekly highlights so I can write a small newsletter-style recap.

## Next steps
- Build a CLI parser and persistence layer.
- Add serialization helpers for JSON and a simple renderer to dump Markdown previews.
- Keep the workflow personal, like a hobby weekend project, and log the story along the way.

## Usage

- `cargo run -- record --network Ethereum --project \"Lazy Ape\" --note \"Claimed on a slow Monday\"`
- `cargo run -- view --count 5` to see the most recent entries without leaving the terminal.
- `cargo run -- summary --period weekly` to turn the ledger into a short recap.
- `cargo run -- export --dest preview.md` to drop a Markdown preview that feels like a quick personal blog post.

## Personal Journal

I keep a short log under `notes/weekend-log.md` to remind myself why a mint felt memorable. It is intentionally informal because NebulaLedger is a side hustle—every weekend I can square away a small entry and see how the project grows.
