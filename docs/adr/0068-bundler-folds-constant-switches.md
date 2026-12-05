# 0068. The bundler folds constant switches

- Status: accepted (owner, 2026-12-04)
- Date: 2026-12-04
- Completes: [0046](0046-one-minifier.md)
- Scope: framework

## Context

Experiments add switches to a bot's source, constants such as `const TYPE_ORDER: bool = false;` that turn a change on or off, and a dropped experiment usually leaves its code in `main` behind its switch, turned off. The minifier's pruning stage (ADR 0045, ADR 0046) removes only the items that rustc reports as never used, and code behind a switch that is off is still used: the condition that reads the switch is decided at run time, as far as the text of the bundle goes.

On 2026-12-04, a coverage measure of `ice-and-fire-v038` (its minified release and its readable copy, each compiled with coverage counters and played 220 games against v038, v030, v020 and v010) found 22.9% of the release's characters, whitespace left out, in code that never ran, and the 7,953 characters of the type table read only by such code: about a third of the paste-ready file. Most of it sits behind three switches that are off: the search's type ordering and its table (`TYPE_ORDER`, E106), the strategic layer (`STRATEGY`, E077) and the opening's joint assignment (`ASSIGN`, E072), about 20,000 characters in all, with 9,556 left under CodinGame's limit. The bundler had no way to see that these conditions never hold.

The owner chose, in a form, that the bundler remove switched-off code by itself, for every release, rather than a rule that removes a dropped experiment's code from the source.

## Decision

1. **The minifier gains a stage, the fold, after the removal of panic messages and before the pruning.** A constant item whose value follows, at compile time, from literals and other such constants (a `bool`, an integer, or an `Option` that is `None` or `Some` of a literal), and whose name is defined once in the bundle and used nowhere else as another kind of name, is a switch. In conditions, each switch is replaced by its value. An `if` whose condition becomes constant keeps only the branch that runs, and a `&&` or `||` decided by a constant operand keeps only what runs. The pruning then removes the items that became unused.
2. **Experiment switches stay in the source.** A dropped experiment's code may stay in `main` behind its switch, turned off, and the minified bundle never carries it.
3. **The readable bundle is unchanged.** It keeps the whole source with its comments, as the reviewable copy of a release (ADR 0045), and `scripts/check-minified.sh` still shows that the two play the same.
4. **The fold is checked like the other stages.** Its output is compiled with rustc 1.90.0, and its report lists the switches folded, the characters saved and the switches left alone with the reason.

## Consequences

- Turning a feature off frees its characters in the release, so the size limit no longer weighs on keeping a dropped experiment's code.
- The source keeps growing with every switch kept, and its reader still meets the switched-off code. Removing a dead feature from the source stays possible, as an ordinary change.
- A switch read only through a value decided at run time (compared with a field, passed as an argument), or in an `if let` or a `match`, is not folded, and its code stays in the bundle: the opening's joint assignment stays for that reason. Such call sites can be rewritten into an `if` on the constant when the characters matter.
- On the plan bot at the time of this record, the fold took the minified bundle from 88,282 to 64,911 characters, with the same answers in 20 games at a fixed search effort.
- The minified bundle and the readable copy differ in more than layout: code present in the readable copy may be missing from the minified one. The same-play check is what ties them together.
