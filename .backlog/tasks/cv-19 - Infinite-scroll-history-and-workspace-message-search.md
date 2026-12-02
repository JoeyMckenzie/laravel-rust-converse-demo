---
id: CV-19
title: Infinite-scroll history and workspace message search
status: Done
assignee: []
created_date: '2026-12-02T18:22:25Z'
labels:
  - backend
  - frontend
  - search
milestone: m-3
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/20
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
type: feature
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Channels no longer stop at the latest 50 messages, and Cmd+K searches every channel in the workspace (pick 2).
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #20. messages is a cursor_paginate scroll prop rendered by a reverse InfiniteScroll (new messages still arrive over Echo), and Postgres full-text search filters on the workspace's channels.
<!-- SECTION:FINAL_SUMMARY:END -->
