---
id: CV-18
title: Live channels with Reverb, presence, and typing whispers
status: Done
assignee: []
created_date: '2026-12-02T18:22:24Z'
labels:
  - realtime
  - backend
  - frontend
milestone: m-3
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/19
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
type: feature
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Messages, unread badges, who's online, and typing update in every open tab without a refresh (pick 1).
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #19. MessageCreated broadcasts on private channels, unread counts refresh per user as a live prop, a workspace presence channel shows who's online, typing uses Echo whispers, and a reverb service runs locally.
<!-- SECTION:FINAL_SUMMARY:END -->
