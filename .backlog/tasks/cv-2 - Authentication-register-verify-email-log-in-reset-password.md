---
id: CV-2
title: 'Authentication: register, verify email, log in, reset password'
status: Done
assignee: []
created_date: '2026-12-02T18:22:19Z'
labels:
  - backend
  - frontend
  - auth
milestone: m-1
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/2
type: feature
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users can register, verify their email, log in and out, and reset a forgotten password. The dashboard requires a verified email.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #2. One handler module per resource (sessions, registrations, password reset links, new passwords, email verification), using the framework's Auth<User> and throttled auth routes.
<!-- SECTION:FINAL_SUMMARY:END -->
