I will inspect the install pages, package metadata, and gate checks named by the task.
I will replace registry status claims with install commands followed by source build steps.
I will add or update a focused page check and run only focused checks allowed by the session.
The user page self-test and focused Rust tests passed after correcting the command-order rule.
I will inspect the diff and ensure no tracked generated files or missed named pages remain.
The pages are assume-unchanged in the shared git index, and index updates are read-only here; the requested content is present in the working tree but cannot be captured as a diff in this session. I will report this capture blocker and the passing focused checks.
