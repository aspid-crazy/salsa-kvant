# salsa-kvant

Vendored fork of [salsa](https://github.com/salsa-rs/salsa) **0.27.0** with a
minimal, **additive** delta enabling **per-key demand eviction** of tracked-fn
memo *values* (used by kvant-cloud's code-intel engine to reclaim HIR/diagnostics
memory at editor-close — measured ~92% reclaim, 1257→99 MB on 1500 modules,
0 recompute).

This repo is consumed as a git **submodule** at `vendor/salsa-kvant` of
`aspid-crazy/kvant-cloud` and wired in via `[patch.crates-io]` in
`services/code-intel-rs/Cargo.toml`.

## Crates

| Dir | Crate | Delta vs stock 0.27.0 |
|---|---|---|
| `salsa-demand/` | `salsa` | `EvictionPolicy::enqueue` (default-noop) + `IngredientImpl::enqueue_eviction` forwarder |
| `salsa-macros-demand/` | `salsa-macros` | `eviction = <path>` proc-macro option (mutually exclusive with `lru`) |
| `salsa-macro-rules-demand/` | `salsa-macro-rules` | generated `enqueue_eviction(db, args..)` accessor |

Everything else is byte-identical to upstream salsa 0.27.0. The crates resolve
one another through the consumer's workspace `[patch.crates-io]`, not by internal
relative paths.

## Why a fork

salsa 0.27 ships a public, pluggable `EvictionPolicy` trait and already drains it
in `IngredientImpl::reset_for_new_revision` via the value-only eviction path
(`evict_value_from_memo_for` — nulls `memo.value` but keeps the dependency node +
`verified_at` + backdate). The delta only adds an *injection point* so a custom
demand policy can enqueue keys; no control flow is grafted, **zero new `unsafe`**.

When upstream salsa exposes a macro option for custom eviction policies (it is
converging on pluggable eviction), this fork collapses to nothing and the
consumer can drop the patch.

See `docs/_pending/{salsa-0.27-upgrade,demand-evictor-0.27}.md` in kvant-cloud
for the full rationale, breaking-change migration notes, and measurements.
