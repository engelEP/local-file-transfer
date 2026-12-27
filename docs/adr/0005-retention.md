# ADR 0005: deletion by age with a ledger of received files

**Status**: accepted

**Context.** The receiving folder must not grow without limit, but it also holds what the user sends from the phone and, with `--data-dir`, it could be a personal folder.

**Decisions**

- *Files expire 30 days after upload*, configurable. Emptying on exit would cause unexpected losses, and a space limit could delete recent files.
- *A `.received.json` ledger* with the name, size, date and sender of each file. Only what is listed in it and matches exactly is deleted. Deleting everything old in the folder would destroy unrelated files.
- *Listed files are still shared after a restart*, until they expire or are deleted. Otherwise they would take up space without being manageable from the page, especially in a container.
- *When in doubt, keep*: if the ledger is missing or damaged, nothing is deleted or shared.
- *Any authorized device can delete from the page*. Whoever has the PIN already shares the same space, and there is no reliable way to tell which one is the host computer ([ADR 0004](0004-security-model.md)).

**Consequences.** The user must move anything worth keeping; the interface says so. Files received before the ledger existed do not expire. The total space is not bounded within the period.
