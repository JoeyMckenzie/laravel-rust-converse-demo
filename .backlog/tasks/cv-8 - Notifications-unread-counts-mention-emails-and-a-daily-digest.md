---
id: CV-8
title: 'Notifications: unread counts, mention emails, and a daily digest'
status: Done
assignee: []
created_date: '2026-12-02T18:22:21Z'
labels:
  - backend
  - email
milestone: m-1
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/9
type: feature
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Unread counts per channel, an email when someone @mentions you, and a daily unread digest, with Mailpit to read every email locally.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #9. Unread counts cached in Redis, a queued mention email, SendUnreadDigests scheduled daily at 08:00 (digest:send runs it now), and a mailpit service.
<!-- SECTION:FINAL_SUMMARY:END -->
