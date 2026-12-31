I will inspect the remaining lint exceptions and the repository rules.
I will remove correctable C exceptions without changing the public API or results.
I will update the lint baseline and change log, then run focused checks.
The session rules reserve the full gate for merge tests.
The base lint check reports 17 exceptions. I added a regression check that permits only the required Rust rounding exception; I will fix the C macro signatures and included test fragments.
