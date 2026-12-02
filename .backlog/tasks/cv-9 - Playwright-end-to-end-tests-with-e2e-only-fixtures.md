---
id: CV-9
title: Playwright end-to-end tests with e2e-only fixtures
status: Done
assignee: []
created_date: '2026-12-02T18:22:21Z'
labels:
  - testing
milestone: m-0
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/10
type: chore
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Browser flows against the real app, Postgres, Redis, RustFS, and Mailpit.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #10. npm run test:e2e starts the app with APP_ENV=e2e on port 8100 against laravel_e2e; fixtures in src/routes/e2e.rs register only in that environment.
<!-- SECTION:FINAL_SUMMARY:END -->
