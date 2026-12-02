---
id: CV-21
title: Invite people by email with a durable workflow
status: Done
assignee: []
created_date: '2026-12-02T18:22:25Z'
updated_date: '2026-12-02T19:13:54Z'
labels:
  - backend
  - frontend
  - email
milestone: m-5
dependencies: []
references:
  - https://github.com/JoeyMckenzie/laravel-rust-converse-demo/pull/24
  - >-
    https://ampcode.com/artifacts/converse-what-to-add-next-and-laravel-cloud-readiness-b0a59b5a-3936-4b96-9194-868d310a783c
priority: high
type: feature
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Pick 3. Owners invite any email address. The invitee gets a signed link that expires in 7 days, signs up or signs in, and lands in the workspace; a reminder goes out after 3 days. The members page lists pending invites. Merged in #24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Owners can invite an address with no Converse account from the members page
- [x] #2 The invite link is signed and expires with the invite after 7 days
- [x] #3 One reminder email goes out if the invite isn't accepted within 3 days
- [x] #4 Owners see pending invites with their expiry on the members page
- [x] #5 A guest can sign up from the link and land in the workspace's #general
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged in #24. Owners invite any email from the members page. The invite_member workflow sends the invitation, waits up to 3 days for acceptance, then sends one reminder. The signed link expires with the invite after 7 days, a guest can sign up and land in #general, and owners see pending invites with their expiry.
<!-- SECTION:FINAL_SUMMARY:END -->
