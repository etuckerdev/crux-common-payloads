# `crux-common-payloads`

A crate for standard data transfer objects (DTOs) used by out-of-the-box Minds in the CRUX framework.

## Purpose

This crate separates "application-level" types from the "framework-level" core API. It provides common, reusable data structures for standard inputs and outputs, promoting consistency across different Minds.

## Quality Checklist

- [ ] Payloads are for real data transfer between Minds.
- [ ] No "template" or "example" outputs are defined in the structures.
- [ ] Structures are flexible enough to handle real, variable data from LLMs.
- [ ] All payload types are validated against the "NO_FAKE_SHIT.md" rules.
