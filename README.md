# OpenHoldem

OpenHoldem is a browser-based no-limit Texas Hold'em game for two to ten
players using play chips. Create a table, invite players with a room code,
and choose numeric balances or chip stacks with automatic or custom
denominations. Registered accounts keep lifetime statistics. Guests can play
without creating an account.

## Run on Windows

Download the Windows x64 ZIP from [GitHub Releases](https://github.com/slashhd/HostedPoker/releases)
and extract it into a writable folder. Run **Start OpenHoldem.cmd** and open
[http://127.0.0.1:3000](http://127.0.0.1:3000). Keep the server window open
while you play. The ZIP includes the server and frontend.

The ZIP stores `openholdem.sqlite` next to `openholdem.exe`. Keep that file
when moving or updating your installation.

## Deploy on Linux

The Linux x86-64 tarball is available from
[GitHub Releases](https://github.com/slashhd/HostedPoker/releases). Use
`openholdem --server` behind a local HTTPS reverse proxy. The
[Linux deployment guide](deploy/linux/README.md) includes Caddy and systemd
configuration and explains where the server stores SQLite data.

## Run from source

Install the Node.js version in [.node-version](.node-version) and the npm
version in [frontend/package.json](frontend/package.json). Install Rust through
rustup, which selects the version in [rust-toolchain.toml](rust-toolchain.toml).
Cargo needs the native C build tools for your platform to compile bundled SQLite.
In Windows PowerShell, use `npm.cmd` in the commands below if script execution
blocks `npm`.

Install dependencies, build the frontend, and start the server from the
repository root.

```sh
npm --prefix frontend ci
npm --prefix frontend run build
cargo run --locked --manifest-path backend/Cargo.toml -- --local
```

Open [http://127.0.0.1:3000](http://127.0.0.1:3000). Use the exact address
printed at startup so the browser and server agree on the origin. The Rust
server serves the built frontend, HTTP API, and WebSocket endpoint together.
Rebuild the frontend and restart the server to pick up frontend changes. Stop
the server with Ctrl+C.

| Environment variable | Default | Purpose |
| --- | --- | --- |
| `OPENHOLDEM_PORT` | `3000` | Loopback HTTP port, from 1 to 65535. |
| `OPENHOLDEM_DB_PATH` | `backend/openholdem.sqlite` | SQLite file. The parent directory must already exist. |

The `--local` mode binds to `127.0.0.1`. SQLite stores
registered accounts and completed-hand statistics. Rooms and hands in progress
live in memory and disappear when the server restarts.

## Play a hand

1. Choose **Create an account**, **Sign in**, or **Continue as guest**.
2. In the **Poker lobby**, create a table and choose its seats, blinds, timer,
   buy-ins, and chip mode. Set a password to restrict entry, or use **Hide from
   lobby** to make the table discoverable by code only. The host can edit the
   settings before the first hand while seated alone. The custom timer accepts
   whole seconds from 1 to 600.
3. Open the same address in a private window or another browser profile, enter
   as a guest, and join with the eight-character table code and password if set.
4. With at least two eligible players seated, the host can choose **Start hand**.
   The table shows available actions to the player whose turn it is. With chip
   stacks enabled, click your own chips to draft a payment, then confirm a legal
   action. **Clear selection** resets the draft.

Custom chip tables accept up to eight denominations and require denomination
`1`, which can have a count of zero. The denomination values and counts
determine the fixed buy-in.

## Table rules

OpenHoldem uses a house rule for turn order. The small blind has the first
opportunity to act on every street, including heads-up. Action proceeds
clockwise and skips seats that cannot act. The minimum opening bet is the big
blind. The minimum full raise adds the last full bet or raise increment on
the current street. A shorter voluntary wager requires an all-in.

At showdown, each eligible player uses the best five-card combination from
their two hole cards and the board. The highest hand wins each pot. Equal
hands split the pot, and unmatched bets are returned.

Chip stacks retain their denominations across actions, hands, and page
reloads while the room is running. Payments use existing chips when possible.
The server makes change when it cannot make the payment or distribute the
pot exactly with the chips on hand.

The server saves the hand before publishing final stacks and the result.
At a contested showdown, the table shows the cards of non-folded players.
**Retry saving hand** is available to the host if saving fails. The next hand
can start after the result timer expires or all eligible players vote
**Skip result**. Registered players can find saved results under **Player Stats**
in the lobby. Use **Leave table** to release your seat before signing out.

## Development

| Path | Contents |
| --- | --- |
| [backend/](backend/) | Rust poker engine, Axum HTTP and WebSocket services, and SQLite persistence. |
| [frontend/](frontend/) | React and TypeScript client built with Vite. |
| [e2e/](e2e/) | Playwright browser tests. |

Run the checks from the repository root after installing frontend dependencies.

```sh
cargo fmt --manifest-path backend/Cargo.toml -- --check
cargo test --locked --manifest-path backend/Cargo.toml
npm --prefix frontend run lint
npm --prefix frontend run typecheck
npm --prefix frontend test
```

Some frontend tests invoke Rust to check protocol and chip fixtures. Install
Chromium once to run both browser suites.

```sh
npm --prefix frontend exec -- playwright install chromium
npm --prefix frontend run test:e2e
npm --prefix frontend run test:access
```

`test:e2e` starts Vite for frontend smoke tests and chip-worker tests.
`test:access` builds the frontend and starts local Rust servers with separate
test databases for sign-in, lobby, table settings, and multiplayer gameplay.

To build the Windows x64 release ZIP, install the frontend dependencies
and run the packaging script from the repository root in PowerShell.

```powershell
npm.cmd --prefix frontend ci
& .\scripts\package-windows.ps1
```

The script writes the ZIP and its SHA-256 checksum to
`backend/target/packages/`. Pass `-OutputDirectory` to choose another folder.

To build the Linux x86-64 release from source, install `musl-tools` and Python 3
on the build host, then run these commands from the repository root.

```sh
rustup target add x86_64-unknown-linux-musl
npm --prefix frontend ci
bash scripts/package-linux.sh
```

The script writes a tarball and its SHA-256 checksum to
`backend/target/packages/`. Pass an output directory as its first argument to
build elsewhere.

## Developer references

- [HTTP and WebSocket protocol](backend/src/protocol/README.md)
- [Backend chip solver and ownership](backend/src/engine/chips/README.md)
- [Frontend chip previews and fixture regeneration](frontend/src/utils/README.md)
- [Frontend layout and interaction guidelines](frontend/DESIGN.md)
