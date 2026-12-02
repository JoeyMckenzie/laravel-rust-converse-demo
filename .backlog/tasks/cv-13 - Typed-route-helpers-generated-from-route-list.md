---
id: CV-13
title: Typed route helpers generated from route:list
status: Done
assignee: []
created_date: '2026-12-02T18:22:23Z'
labels:
  - frontend
  - tooling
milestone: m-2
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/14
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Wayfinder-style typed route helpers so the frontend never hand-writes URLs.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #14. scripts/generate-routes.ts reads route:list --json and writes resources/js/routes.ts (npm run routes:generate).
<!-- SECTION:FINAL_SUMMARY:END -->
