# LLM Usage Policy

> **Last updated:** 2026-07-17 <br>
> **Applies to:** All AI-assisted development within the `vutils` project.

---

## 1. Scope and Philosophy

This document defines the permitted roles for Large Language Models (LLMs) throughout the development lifecycle of `vutils`. Its goal is to harness the productivity benefits of AI assistance while preserving **full human authorship and architectural control** over the codebase.

LLMs are treated as **augmentative tooling**, never as autonomous contributors. Every artifact they help produce is reviewed, understood, and explicitly approved by a human maintainer before integration.

---

## 2. Permitted Use Cases

### 2.1 Documentation and Commentary

LLMs may generate or revise non-code artifacts such as:

- API documentation and doc-comments.
- `README`, `CHANGELOG`, and project governance files.
- Inline code comments that explain *why* something is done, not *what* is done.
- Example snippets and tutorials.

*Rationale:* Documentation benefits from thorough, well-structured prose generation, an area where LLMs excel and where mistakes have minimal runtime impact.

### 2.2 Bulk Mechanical Corrections

LLMs may be tasked with project-wide fixes for shallow, syntax-level issues, including:

- Missing semicolons and braces.
- Trailing commas or incorrect punctuation.
- Typos in identifiers or string literals.
- Repetitive import/module declaration updates.
- Automatic migration of deprecated API calls with a known mechanical mapping.

*Rationale:* These changes are high-volume, low-judgment, and tedious for humans. An LLM can process them faster and with fewer oversights, provided a human verifies the diff.

### 2.3 Test Suite Assistance

LLMs may author or modify test code under the following conditions:

- The test logic is structurally straightforward (assert inputs against expected outputs).
- The test harness follows existing patterns in the repository.
- The generated tests target **existing public APIs**, and they do not drive the design of new interfaces.
- A human confirms the tests compile, pass, and meaningfully cover the intended behaviour.

*Rationale:* Tests are often repetitive to write but critical to maintain; LLM assistance reduces friction while human review preserves rigour.

---

## 3. Prohibited Use Cases

The following activities are **never** delegated to an LLM without explicit, line-by-line human approval:

| Prohibition | Rationale |
|---|---|
| **Architectural decisions** (choosing crate dependencies, module layout, or public API shape). | These set the project's long-term direction and must reflect the maintainer's design intent. |
| **Creation of public-facing functions**: LLMs may not introduce new public symbols (`pub fn`, `pub struct`, `pub trait`, etc.) without a human-authored specification. | Unsanctioned public API surfaces create stability and maintenance liabilities. |
| **Wholesale refactoring** (complete rewrites of modules, data structures, or algorithms). | The risk of subtle behavioural change is too high for unsupervised generation. |
| **Blind code generation** (producing files outside the scope of a specific, human-issued task). | Every line in the repository must be attributable to a deliberate decision. |
| **Security-sensitive logic** (cryptography, input validation, privilege escalation boundaries). | LLMs have no threat model awareness and may introduce subtle vulnerabilities. |

This list is illustrative, not exhaustive. When in doubt, the default answer is **no**.

---

## 4. Human Supervision Requirements

Every interaction with an LLM that produces or modifies source code **must** satisfy the following workflow:

1. **Task specification**: A human clearly describes what needs to change and why.
2. **Generation**: The LLM produces a diff or file.
3. **Review**: The human reads every changed line, verifying correctness and style.
4. **Testing**: The human runs the full test suite (`cargo test`).
5. **Integration**: The human commits the change with a meaningful message.

Steps 3–5 are **never** skipped or automated.

---

## 5. File-Level Attribution

Every file modified by an LLM **must** include an attribution block at the end of the file, documenting what was changed. This keeps the audit trail at the source level.

The block follows this format:

```
// Claude's task:
//   - <short description of each change made>
```

For example:

```
// Claude's task:
//   - Added unit tests for file_duration and average_decibels in tests/utils_tests.rs
//   - Added average_decibels call to main.rs alongside the existing file_duration call
//   - Fixed doctest in silence_detect.rs (removed stray ? operator that shadowed the Result type)
```

Multiple changes in a single session are grouped under one block. If the file is later modified by a human, the block should be updated or removed to reflect current ownership.

Note: If the file is not a rust file, like a .ps1 or .sh, use the native comment of the language.

---

## 6. Responsibility

**Saulo Henrique (SauloHS)** is the sole responsible party for all code in this repository, whether authored directly or generated with the assistance of LLMs. No AI tool assumes ownership, liability, or authorship of any artifact within the project.

---

## 7. Enforcement

Violations of this policy (e.g., unreviewed LLM-generated code merged into `main`) should be treated as regressions: reverted or fixed, and the incident documented so the policy can be improved.

