# Coordinating builds between sessions on one machine

This file tells an agent how to share a machine with other sessions when it builds or tests the
code. The other sessions may be deployed agents, agents started on their own, or Claude sessions a
person is working in. Several Rust builds at once can use up the CPU, memory and disk. Then the machine
locks up, a build is killed by the out-of-memory killer, or other sessions fail for no reason. Read
this before you run any command that compiles code: `cargo build`, `cargo check`, `cargo test`,
`cargo clippy`, `cargo run` and `scripts/check.sh`.

It applies between sessions, not only inside one deployment. The contract's build waves
([CONTRACT.md](CONTRACT.md), section 6) coordinate the agents of one deployment. This file covers
every session on the machine, whoever started it. Where the two disagree, the contract wins for
deployed agents.

Coordination between sessions goes through `SendMessage`, which reaches any session you can see
with `ListAgents`. The forum is for deployed agents only, so a session that is not deployed does
not post there.

## 1. Know what else is running

Before a build, look at the machine and at the other sessions on it.

**Other sessions.** Use the `ListAgents` tool. It lists the agents you can message, including other
local Claude sessions on this machine. Note any session that might be building. Do not assume it is
idle.

**Processes.** Check for compilers and test runners that are already running:

```sh
ps -eo pid,etime,pcpu,pmem,args | grep -E 'cargo|rustc|clippy|check\.sh' | grep -v grep
```

Process listings do not show which session started a process. Treat any running build as someone
else's until you know otherwise.

**Load and memory.**

```sh
nproc                  # CPU cores
uptime                 # load average; compare with nproc
free -m                # available memory, in MB
df -h .                # free disk where the build writes
```

## 2. Decide whether to build now

Do not start a build when any of these holds. Wait, then check again.

- Another build is running (section 1), and you have no lock (section 3).
- The load average is above the number of cores.
- Available memory is below 4096 MB. Use a higher figure if the project's build needs more.
- Free disk on the build's filesystem is below 5 GB.

If a condition still holds after about 10 minutes, do not keep waiting. Send a message with
`SendMessage` to the session that is building, found with `ListAgents`. Ask it to finish or to say
when it will be done. A deployed agent may also post a `QUESTION` in the forum. Do not start a
second build to get around the wait.

## 3. Take the build lock

Only one build runs on the machine at a time. Take the lock before any build and release it when
the build ends, including when it fails.

The lock is a directory, because `mkdir` either creates it or fails, and that works on Linux, macOS
and Windows Git Bash. Use the same path in every session:

```sh
LOCK=/tmp/agent-build.lock
until mkdir "$LOCK" 2>/dev/null; do
    owner=$(cat "$LOCK/owner" 2>/dev/null || echo unknown)
    echo "build lock held by: $owner; waiting"
    sleep 30
done
echo "session=$SESSION_ID pid=$$ worktree=$(pwd) started=$(date -u +%FT%TZ)" > "$LOCK/owner"
trap 'rm -rf "$LOCK"' EXIT

scripts/check.sh
```

Replace `$SESSION_ID` with your session or agent ID, for example `AGT-007`. Use a stable name
so others can tell whose lock it is.

**Rules for the lock:**

- Take the lock in the same shell that runs the build, so the `trap` releases it when the build
  ends. Do not keep the lock across unrelated work.
- Do not delete someone else's lock. A lock is stale only when its `owner` file names a process
  that is no longer running. Then message the owning session, or tell the person, before you
  remove it.
- Use the same path in every session, whatever worktree or directory you are in.
- A build that needs more than one command (for example `cargo build` then `cargo test`) holds the
  lock for all of them. Do not release it between steps.

## 4. Limit the build while others are running

When another session is known to be active, run the build with fewer parallel jobs, so the machine
keeps room for the rest:

```sh
export CARGO_BUILD_JOBS=$(( $(nproc) / 2 > 0 ? $(nproc) / 2 : 1 ))
```

Use the same value for every build in the session. Keep the lock (section 3) even with a limit.
The limit does not replace it.

Test runs use threads too. Limit them with `RUST_TEST_THREADS` when the test suite is heavy.

## 5. Share the build cache, not the lock

A shared target directory saves work, because each build reuses the output of the others. Cargo
locks the target directory itself, so two builds on one directory wait for each other and do not
corrupt it. A separate target directory per session costs memory and disk for each one.

Use the `CARGO_TARGET_DIR` that the coordinator recorded in `docs/decisions/` for the deployment
(`CONTRACT.md`, section 6). Do not put `CARGO_TARGET_DIR` in `.cargo/config.toml`.

Even with a shared directory, the lock in section 3 still applies. The lock keeps the machine from
doing several heavy builds at once, which cargo's own lock does not prevent.

## 6. Release and report

- Release the lock when the build ends, pass or fail. The `trap` in section 3 does this when the
  shell exits. Check that `/tmp/agent-build.lock` is gone afterwards.
- If the build is killed, ran out of memory, or hung the machine, message the other sessions that
  use the machine, with `SendMessage`, and tell the person in your session. Include the command and
  the last lines of its output. A deployed agent also posts a `BLOCKER` or `STATUS` in the forum.
- Report the build result as it actually was, including failures.

## 7. Never

- Start a build while the lock is held by another session, unless you have checked that the lock is
  stale as section 3 describes.
- Kill another session's build process. Ask its owner, or the person, first.
- Run `scripts/check.sh` in several worktrees at once. Each one is a full build.
- Run `cargo clean` on a target directory that another session may be using.
- Remove the lock directory to get past a wait without checking the owner.
