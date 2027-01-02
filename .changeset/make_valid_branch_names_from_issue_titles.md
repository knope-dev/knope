---
knope: patch
---

# Make valid branch names from issue titles with punctuation

`SwitchBranches` (and the `IssueBranch` variable) built the branch name by replacing spaces in the issue title with `-`, so a title ending with `.` or containing characters like `..`, `:` or `?` produced a name Git rejects. Only letters and digits from the title are kept now, joined by `-`.
