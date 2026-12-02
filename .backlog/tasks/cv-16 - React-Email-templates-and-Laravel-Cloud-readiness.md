---
id: CV-16
title: React Email templates and Laravel Cloud readiness
status: Done
assignee: []
created_date: '2026-12-02T18:22:24Z'
labels:
  - email
  - infra
milestone: m-4
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/22
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
type: feature
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rebuild emails as React Email templates and make the code changes Laravel Cloud needs (picks 6 and the Cloud sections of the research).
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #22. Emails are React Email components exported to minijinja views at build time (committed, so cargo test needs no Node). The digest runs on_one_runner, and s3 is a default app feature so Cloud can build with --no-default-features.
<!-- SECTION:FINAL_SUMMARY:END -->
