# ADR 15: Database Access for Queries and Lock Contention

Status: Accepted

Date: 2026-12-23

Deciders: Project Lead

## 1. Context and Problem Statement

A command that reads and then writes can fail at once with `database is locked`, although every connection has a busy timeout of 5 seconds ([#209](https://github.com/CarloMicieli/rusty-shed/issues/209)).

`SqliteUnitOfWork` opens a transaction with a plain `BEGIN`, which takes no lock. The transaction becomes a reader with its first `SELECT` and asks for the write lock only with its first write. SQLite does not apply the busy timeout to that upgrade, because waiting could deadlock.

[ADR 5](0005-implementation-of-cqrs-pattern-for-read-operations.md) sends queries through the same unit of work. The unit of work therefore cannot tell whether it will write, and any change to how it starts also affects every query.

### How SQLite behaves

Measured with two connections, a timeout of 1 second and SQLite 3.46.1. The application uses WAL; `#[sqlx::test]` databases use the default `delete` mode.

| Second connection                                 | WAL                             | `delete`            |
| ------------------------------------------------- | ------------------------------- | ------------------- |
| `BEGIN`, read, write while another one is writing | Fails at once (`BUSY`)          | Fails at once       |
| `BEGIN`, read, another one commits, then write    | Fails at once (`BUSY_SNAPSHOT`) | The other one waits |
| `BEGIN`, write first while another one is writing | Waits                           | Waits               |
| `BEGIN IMMEDIATE` while another one is writing    | Waits                           | Waits               |
| Read while another one is writing                 | Succeeds                        | Succeeds            |

In the second row nobody holds the lock any more: the snapshot of the transaction is out of date, and only starting it again helps.

### Why it is seen more often now

The weakness is as old as the unit of work. What is new is a test that triggers it.

- [#192](https://github.com/CarloMicieli/rusty-shed/pull/192), merged on 2026-12-22, added the prototype commands and the test `prototypes_are_created_changed_and_deleted`. All three known CI failures are in that test, at the same line: [one on #201](https://github.com/CarloMicieli/rusty-shed/actions/runs/51170150809), then two in a row on `main`, after [#195](https://github.com/CarloMicieli/rusty-shed/actions/runs/51258078158) and after [#198](https://github.com/CarloMicieli/rusty-shed/actions/runs/51260550411).
- The test creates a duplicate, which is refused by a unique constraint **after** the insert has taken the write lock. It then updates a prototype, which reads before it writes.
- The refused command drops its unit of work. sqlx only queues the rollback on the thread of that connection, so the next command can start on another connection before the lock is released.
- It depends on timing, and mostly on the number of cores. On 24 cores the test failed once in 3,740 runs. Limited to 4 cores, with 16 copies in parallel, it fails in more than a third of the runs.
- Nothing after #192 made it worse. #195 and #198 do not change the code of the prototypes, and the failure rate is the same before and after them:

| Version, on 4 cores                                        | Runs  | `database is locked` |
| ---------------------------------------------------------- | ----- | -------------------- |
| #192 (`3882f1aa`)                                          | 1,595 | 590 (37%)            |
| #195 (`ba89b599`)                                          | 3,269 | 1,287 (39%)          |
| #195, with `BEGIN IMMEDIATE` in the unit of work (a trial) | 1,649 | 0                    |

No failure in the installed application has been recorded. It is exposed to the same race, and to two commands that really write at the same time, such as an import and an edit.

### Current use of the unit of work

Counted by function name on `ba89b599`, so the numbers are approximate:

- 142 handlers open a unit of work, and about 48 of them only read.
- 11 of those 48 never commit; the others commit a transaction that changed nothing.
- 18 of the 22 repository traits contain both reads and writes. The separate query repositories described in ADR 5 mostly do not exist.

## 2. Decision Drivers

- A command waits for another writer, up to the busy timeout, instead of failing at once.
- The unit of work stays transactional: all the changes of a command are saved, or none. `BEGIN IMMEDIATE` is compatible with this, because it only changes when the lock is taken.
- Queries do not wait for writers, and do not make writers wait.
- A read that starts after a write has completed always sees that write. This is a desktop application with one user, who would notice any stale data.
- A query made of several statements can still see one consistent state.
- The safe way is the default one, and is hard to forget in a new command.
- The cost of migrating the existing handlers, repositories and mocks.

## 3. Considered Options

The options are not exclusive. The issue also proposed a second unit of work reserved for writes. It is replaced here by Option 2, which separates the queries instead and leaves one unit of work.

### Option 1: `BEGIN IMMEDIATE` for every unit of work

The unit of work takes the write lock when it starts. Queries keep using it.

- Good, because: it is the smallest change, in one place, and covers every command, present and future.
- Good, because: it removes both immediate failures, `BUSY` and `BUSY_SNAPSHOT`.
- Good, because: ADR 5 stays valid as it is.
- Bad, because: about 48 queries would take a write lock they do not need. Queries that now run in parallel, such as those of the home page, would run one at a time.
- Bad, because: a query could fail after 5 seconds during a long write, such as an import. This gives up the main benefit of WAL.
- Bad, because: the archive export runs inside a unit of work, and would block every write until the file is complete.

### Option 2: A separate way for queries to access the database

Queries stop using the unit of work and get their own entry point, for example `state.read_session()` next to `state.unit_of_work()`. The unit of work is left to the commands that write, and stays transactional.

**On its own this does not fix #209.** Commands would still read before they write inside a plain `BEGIN`, and in WAL the queries are not what holds the lock. It has to be combined with one of:

- `BEGIN IMMEDIATE` in the unit of work. It remains one transaction with the same interface, and only the moment it takes the lock changes. The drawbacks of Option 1 disappear, because no query uses it any more.
- Option 3, which leaves the unit of work as it is but covers fewer cases.

Queries could reach the database in two ways:

|                                   | 2a. Directly from the pool                                        | 2b. A read-only session                                                |
| --------------------------------- | ----------------------------------------------------------------- | ---------------------------------------------------------------------- |
| How                               | Each statement runs on a pooled connection, without a transaction | One connection with a read transaction, closed at the end of the query |
| Consistent across statements      | No: a write can happen in between                                 | Yes, as ADR 5 requires                                                 |
| Protection from accidental writes | Only by the types                                                 | Also by SQLite, with `PRAGMA query_only` on a dedicated pool           |
| Cost                              | Least code                                                        | A new type, and possibly a second pool to configure and close          |

Both see the latest changes. In WAL, a read that starts after a commit sees it, also on another connection: there were no stale reads in 5,000 writes, each followed by a read on another connection, for 2a and for 2b. This depends on two rules:

- A read-only session is opened for one query and closed with it. A session opened before a write keeps showing the old data, so it must never be stored or reused.
- The frontend waits for a command to finish before it reloads. A query sent while the command is still running can return the old data, as it can today.

They differ when a write is committed between two statements of the same query. With 2a the second statement sees the write and the first one did not, so a list and its total could disagree. With 2b both show the state before the write.

- Good, because: queries never wait for a writer in WAL, and the intent of a handler is visible in its code.
- Good, because: a query that tries to write can be refused, by the types or by SQLite.
- Good, because: it completes the separation that ADR 5 describes.
- Bad, because: it replaces the part of ADR 5 that puts queries in the unit of work, and 2a also gives up its consistent reads.
- Bad, because: it is the largest change. About 48 handlers move. If the types are to refuse writes, the 18 mixed traits also need their reads split out, with their mocks.
- Bad, because: some reads are needed on both sides. `create_prototype` returns the view of what it has just written, so it must read inside its own transaction.
- Neutral: it can be done one module at a time. `BEGIN IMMEDIATE` comes last, when no query uses the unit of work any more, so #209 stays open until then.

### Option 3: Roll back explicitly when a command fails

A failed command waits for its rollback before it returns, so the lock is free when the next one starts.

- Good, because: it removes the cause of the failures seen in CI.
- Good, because: queries and ADR 5 are not affected.
- Bad, because: two commands that really write at the same time still fail at once, and so does a command whose snapshot is out of date.
- Bad, because: handlers leave early with `?`. Each of the roughly 94 that write needs a rollback on every error path, or a common wrapper that runs the command and then commits or rolls back.
- Bad, because: a command that is cancelled or panics still relies on the rollback on drop.
- Neutral: `AppUnitOfWork` has only `commit` today and would need a `rollback`.

### Comparison

|                                  | 1. Immediate for all | 2 + immediate   | 2 + 3               | 3. Explicit rollback |
| -------------------------------- | -------------------- | --------------- | ------------------- | -------------------- |
| Failure seen in CI               | Fixed                | Fixed           | Fixed               | Fixed                |
| Two commands writing at once     | Wait                 | Wait            | Still fail          | Still fail           |
| Queries during a write           | Wait, may time out   | Not affected    | Not affected        | Not affected         |
| Safe by default in a new command | Yes                  | Yes             | Only with a wrapper | Only with a wrapper  |
| Effect on ADR 5                  | None                 | Partly replaced | Partly replaced     | None                 |
| Size of the change               | Very small           | Large, in steps | Largest             | Medium               |

With `BEGIN IMMEDIATE`, a command still fails if the lock is held for longer than the busy timeout.

In the trial above, 6 of the 2,372 Rust tests failed. They are all in `budget/infrastructure/repositories.rs`, and drop a table on a second connection while a unit of work is open. They need to drop the table first, or inside the unit of work.

## 4. Decision Outcome

Chosen Option: **Option 2, with a read-only session for queries (2b) and `BEGIN IMMEDIATE` in the unit of work.**

### Rules

- A command that writes uses `state.unit_of_work()`. It starts with `BEGIN IMMEDIATE`, and stays one transaction: all its changes are saved, or none.
- A query uses a read-only session, `state.read_session()`. It never uses the unit of work.
- A session is opened for one query and closed with it. It is never stored or reused, because it keeps showing the data from when it was opened.
- SQLite refuses writes in a session, with `PRAGMA query_only`. A session gives the same repositories as the unit of work, but cannot be committed. The repository traits are therefore not split, and a write in a query is found when it runs, not when it is compiled.
- A command that returns what it has just written reads it inside its own unit of work.
- The transactions opened outside the unit of work, `merge_sellers` and the import, also start with `BEGIN IMMEDIATE`.

### Justification

It is the only option in which commands wait for each other, queries wait for nobody, and a query of several statements sees one consistent state. A query that starts after a command has finished sees its changes. There is no temporary fix: queries leave the unit of work and `BEGIN IMMEDIATE` arrives in the same change.

### Consequences

Positive:

- Commands wait for another writer, up to the busy timeout, instead of failing at once.
- Whether a handler reads or writes is visible in its code, and enforced by the database.

Negative:

- There are two ways to reach the database, and a second pool to configure and close.
- A long write, such as an import, can still make another command time out after 5 seconds.

Neutral:

- This replaces the part of ADR 5 that runs queries in the unit of work. Read models and consistent reads stay as they are.

### Tests

- One connection holds the write lock, a command that reads and then writes is started, and the lock is released shortly after. The command succeeds. The test uses WAL, like the application.
- A command writes, then a query reads the change.
- A write in a read-only session is refused.

## 5. More Information

- [Issue #209](https://github.com/CarloMicieli/rusty-shed/issues/209)
- [ADR 3: Local Persistence Strategy](0003-local-persistence-strategy.md)
- [ADR 5: Implementation of CQRS Pattern for Read Operations](0005-implementation-of-cqrs-pattern-for-read-operations.md)
- [SQLite: Transactions](https://www.sqlite.org/lang_transaction.html)
- [SQLite: Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [SQLite: `sqlite3_busy_handler`](https://www.sqlite.org/c3ref/busy_handler.html)
