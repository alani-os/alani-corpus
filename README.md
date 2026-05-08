# alani-corpus

Corpus schema, sample data, validators, generators, labeling taxonomy, split manifests, and datasheet tooling.

| Field | Value |
|---|---|
| Tier | MVK required |
| Owner | Data and cognition teams |
| Aliases | None |
| Architectural dependencies | `alani-protocol`, `alani-config`, `alani-policy` |

## Quick start

```bash
cargo fmt -- --check
cargo test --all-features
```

## Public skeleton

The crate is `no_std` by default and dependency-free. It currently exposes fixed-capacity Rust contracts for:

- `schema`: `alani.corpus.v1` record fields, source provenance, license state, annotations, redaction state, and built-in label taxonomy.
- `validator`: MVK and release validation profiles with bounded validation reports.
- `splits`: deterministic 70/15/15 split assignment and fixed-capacity split manifests.
- `generator`: deterministic synthetic fixture selection matching the bundle-level sample corpus.

Security-sensitive validation fails closed for prohibited licenses, unapproved non-synthetic sources, rejected annotations, duplicate record identifiers, and unredacted sensitive metadata.

Keep public API changes synchronized with `docs/repositories/alani-corpus.md`, Doc 42, Doc 43, and Docs 52-58.
