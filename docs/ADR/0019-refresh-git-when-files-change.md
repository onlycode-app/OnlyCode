# 0019: Refresh git when files change

- Status: Accepted
- Date: 2026-12-27

## Context

The app asked git for the changes every two seconds. A change made by an agent, an editor or a terminal could take more than two seconds to appear.

## Decision

**The system tells the app when a file changes.** `project` uses the `notify` library, which works on macOS, Linux and Windows. It watches the open folders, their whole repositories and the shared git folder, so commits and branch changes made elsewhere are seen too.

**A change starts a refresh after 50 milliseconds.** This groups the many events of a single save or checkout. Only one refresh runs at a time, and the app then rests for as long as the refresh took. A build that writes thousands of files cannot keep git running all the time.

**The two second timer stays.** Some network drives send no events, and Linux limits how many folders can be watched.

**Two licenses are allowed for one package each** in `.cargo/deny.toml`: CC0-1.0 for `notify` and BSL-1.0 for `xxhash-rust`, which `notify` uses.

## Consequences

- A change appears after about 50 milliseconds plus the time git takes, which is longer in a very large repository.
- Ignored files, such as build output, also start a refresh.
- Commits on the server are only seen after a fetch.
