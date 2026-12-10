# xmip-core-report-ehds

EHDS, as the Regulation Quest probes it (ADR-0072, amendment 2026-12-09).
Regulation (EU) 2025/327 on the European Health Data Space, applying from
2027-03-26: the security and logging its Annex II asks, and the information
on each access its Article 9 gives a person. Xmip is general-purpose
software, not an EHR system. Read beside PDL.

| Item | What it is |
| --- | --- |
| `Ehds` | The `report::Regulation`, offered on every surface as `EHDS`, its requirements in order |
| `A` | c |
| `A` | c |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-09; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
