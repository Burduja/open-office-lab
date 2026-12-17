# open-office-lab

A throwaway Cargo workspace for testing how P4SaMD reports vulnerability findings:
whether each finding is direct or transitive, its dependency chain, and which package
to upgrade (MCRDP4S3-1577, SRS-VD-028/029/030).

The crates pin old, vulnerable versions on purpose. Don't use them.

## Layout

| Crate | Role | Depends on |
|---|---|---|
| `crates/lab-app` | binary | `lab-core`, `lab-legacy`, `chrono 0.4.19`, `smallvec 1.6.0` |
| `crates/lab-core` | library | `chrono 0.4.19`, `regex 1.5.4`, `parking_lot 0.9.0` |
| `crates/lab-legacy` | library | `crossbeam 0.7.3`, `rayon-core 1.5.0` |

`Cargo.lock` holds `smallvec 0.6.13` on purpose (`parking_lot_core` would accept 0.6.14, which is fixed).

## Scenario 1: link the repository and run an SBOM scan and a vulnerability check

| Finding | Versions found | Expected depth | Expected chain, per version | Expected "Upgrade" |
|---|---|---|---|---|
| CVE-2021-25900 `smallvec` | 1.6.0, 0.6.13 | **direct**: 1.6.0 is direct | 1.6.0: `lab-app › smallvec@1.6.0`<br>0.6.13: `lab-core › parking_lot@0.9.0 › parking_lot_core@0.6.3 › smallvec@0.6.13` | `smallvec@1.6.0` (the direct version) |
| CVE-2022-23639 `crossbeam-utils` | 0.6.6, 0.7.2 | transitive | 0.6.6: `lab-legacy › rayon-core@1.5.0 › crossbeam-utils@0.6.6`<br>0.7.2: `lab-legacy › crossbeam@0.7.3 › crossbeam-utils@0.7.2` | two packages: `rayon-core@1.5.0`, `crossbeam@0.7.3` |
| CVE-2020-26235 `time` | 0.1.45 | transitive | `lab-app › chrono@0.4.19 › time@0.1.45` | `chrono@0.4.19` |
| CVE-2022-24713 `regex` | 1.5.4 | **direct**: declared by member `lab-core`, which `lab-app` uses | `lab-core › regex@1.5.4` | `regex@1.5.4` |
| CVE-2020-35910..35914 `lock_api` | 0.3.4 | transitive | `lab-core › parking_lot@0.9.0 › lock_api@0.3.4` | `parking_lot@0.9.0` |
| CVE-2021-32810 `crossbeam-deque` | 0.6.3 | transitive | `lab-legacy › rayon-core@1.5.0 › crossbeam-deque@0.6.3` | `rayon-core@1.5.0` |

What each row checks:

- `smallvec`: the original bug, like `zip` in the backend. A package at two versions, one direct and one transitive, used to be reported at the lowest version and marked by the wrong one. The Package cell must list both versions.
- `crossbeam-utils`: two transitive versions reached through different parents. The upgrade line names both parents.
- `regex`: a workspace member depending on another member. Members are where chains start and are never something to upgrade.
- `time`, `lock_api`, `crossbeam-deque`: plain transitive findings with one parent to upgrade.

Findings from `crossbeam-queue` and `memoffset` show up too. They're plain transitive rows.

## Scenario 2: import a hand-made SBOM

The files in `sbom-fixtures/` are CycloneDX documents for the cases a real scan can't produce. Import each one with the SBOM import, ideally into its own software item so the findings don't mix, then run a vulnerability check. Trivy doesn't read them when it scans the repository.

| File | Finding | Expected |
|---|---|---|
| `01-no-graph.json` | `smallvec`, `time`, `crossbeam-utils` | The SBOM has no dependency graph. Every row is **transitive**, even `smallvec`. The chain reads "no dependency graph" and the upgrade line reads "Package to upgrade unknown". |
| `02-unreachable-and-incomplete.json` | `crossbeam-utils` 0.7.2 + 0.6.6 | 0.7.2 has a chain (`lab-partial › crossbeam@0.7.3 › crossbeam-utils@0.7.2`), but nothing reaches 0.6.6. Upgrade `crossbeam@0.7.3` · some versions unknown. |
| | `lock_api` 0.3.4 | Nothing reaches it: the chain reads "not reachable" and the upgrade line reads "Package to upgrade unknown". |
| | `time` 0.1.45 | `lab-partial › chrono@0.4.19 › time@0.1.45`, Upgrade `chrono@0.4.19`. |
| `03-long-chain.json` | `time` 0.1.45 | 36 packages sit between the root and `time`. The chain is cut to 32 steps: "…" before `time@0.1.45`, plus the "Chain shortened" note. Upgrade `p4s-lab-hop-01@1.0.0`. |

`sbom-fixtures/make_fixtures.py` regenerates the files.

## Scenario 3: findings from before the fix

A finding from an SBOM scanned before the backend recorded chains has no chain. Its chain reads "Chain not recorded yet: run a new SBOM scan and vulnerability check". Check it on any software item scanned before the update, before you rescan it.
