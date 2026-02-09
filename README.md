# frozen‑cobalt‑meadow

A lightweight repository for hosting small, isolated proof‑of‑concepts.  
Each PoC lives in its own folder and focuses on a single, clearly defined experiment or integration.  
The goal is to keep experiments reproducible, self‑contained, and easy to archive or discard.

## Purpose

- Provide a clean space for short‑lived technical experiments
- Keep PoCs isolated so they never interfere with one another
- Maintain a simple, predictable structure for future exploratory work
- Allow rapid iteration without committing to long‑term project overhead

## Structure

proof-of-concepts/
    <poc-name>/
        README.md
        source files for that specific experiment

Each PoC folder documents itself and contains only what it needs.

## Conventions

- `proof-of-concepts/` holds all experimental work
- Each PoC uses its own naming, versioning, and internal layout
- `.gitignore` keeps the repo clean by excluding build artifacts and temporary files
- No PoC is assumed to be production‑ready

## Status

Active experimental repository. Contents may change frequently.
