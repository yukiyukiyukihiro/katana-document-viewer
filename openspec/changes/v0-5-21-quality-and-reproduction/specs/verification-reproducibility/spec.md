## Purpose

KDV のリリースで同じ入力、同じ品質条件を再現し、検査失敗時には対象ファイルと実行した操作を判別できる検証方法を定める。

## ADDED Requirements

### Requirement: Preserve the complete workspace lint contract

The workspace SHALL apply the complete pinned KAL rule set together with the existing KDV boundary and file length checks.

#### Scenario: A standard rule is violated

- **WHEN** a Rust source fails a standard KAL rule outside the three strict checks
- **THEN** the workspace verification fails and identifies the source

### Requirement: Compare native Linux renderings against independent references

The release verification SHALL preserve the independent KatanA references and require a score of at least 95 for each of the body, diagram and export comparisons.

#### Scenario: Linux ARM64 uses the native rendering environment

- **WHEN** the Linux render dependencies and fixture set are installed
- **THEN** each comparison uses the Linux reference and retains the score threshold and dimensions

### Requirement: Distinguish sidebar file failures

The sidebar verification SHALL identify the operation and target for the failing attempt and validate recovery with the same output path.

#### Scenario: A file becomes inaccessible after hover

- **WHEN** the selected Markdown or the click image destination disappears during a large screenshot
- **THEN** the failing attempt is reported separately from recovery and all five images must be freshly written on recovery
