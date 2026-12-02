---
id: CV-1
title: Set up Amp orbs with Postgres, Redis, and RustFS
status: Done
assignee: []
created_date: '2026-12-02T18:22:18Z'
labels:
  - infra
milestone: m-0
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/1
type: chore
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fresh orbs should start with the full app stack installed, built, and migrated, so the repo works as a sandbox for real Laravel features.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #1. .agents/setup installs Postgres 18, Redis, and RustFS 1.0.7 as systemd services, installs Rust and npm dependencies, builds assets, and migrates. .amp/services.yaml runs the app behind a portal and a queue worker.
<!-- SECTION:FINAL_SUMMARY:END -->
