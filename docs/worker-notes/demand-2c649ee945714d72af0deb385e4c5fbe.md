Review the existing verification followups and the retained Python wheel failure.
Add a focused regression before repairing the missing native library in the test package.
Run focused checks through mw-test; leave the full gate to merge tests.
The retained failure comes from Python binding verification; checking native staging and child-process imports before repair.
