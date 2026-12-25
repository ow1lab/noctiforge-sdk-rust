# Domain Docs

This repo uses a single bounded context.

## Before exploring

- Read `GLOSSARY.md` at the repo root.
- Read ADRs in `docs/adr/` that touch the area being explored.

If these files do not exist, proceed silently. The `domain-modeling`
skill creates them lazily when terms or decisions are resolved.

## Layout

- `GLOSSARY.md`: shared domain vocabulary.
- `docs/adr/`: architecture decision records.

## Use the glossary's vocabulary

Use glossary terms in issue titles, proposals, hypotheses, and test names.
Avoid synonyms the glossary explicitly excludes.

If a needed concept is absent, reconsider whether it belongs to the domain.
If it does, note the gap for `domain-modeling`.

## Flag ADR conflicts

If a proposal contradicts an existing ADR, identify the conflict explicitly
and explain why reopening the decision may be worthwhile.
