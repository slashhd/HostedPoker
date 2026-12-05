# OpenHoldem on Linux

The Linux x86-64 package contains a statically linked server and its browser
assets. It runs behind Caddy on the same host. Caddy handles HTTPS and
WebSocket upgrades. OpenHoldem uses a Unix socket and the configured public
origin to validate browser requests and issue Secure cookies.

## Install the release

Point your hostname at the server and make ports 80 and 443 reachable. Install
Caddy as a system service with a dedicated `caddy` user. Start with the two
configuration examples in this directory. [Caddy HTTPS setup](https://caddyserver.com/docs/quick-starts/https)

Download the Linux tarball and its checksum from
[GitHub Releases](https://github.com/slashhd/HostedPoker/releases). Verify
the checksum in the directory containing both downloads.

```sh
sha256sum --check OpenHoldem-v*-linux-x64.tar.gz.sha256
```

In the examples, substitute the actual archive name and your hostname.
Create the service account and install the verified archive.

```sh
sudo useradd --system --user-group --home-dir /var/lib/openholdem --shell /usr/sbin/nologin openholdem
sudo usermod --append --groups openholdem caddy
sudo install -d -m 0755 /opt/openholdem
sudo tar -xzf OpenHoldem-v1.1.1-linux-x64.tar.gz -C /opt/openholdem
sudo install -m 0644 /opt/openholdem/deploy/openholdem.service /etc/systemd/system/openholdem.service
```

Create `/etc/openholdem.env` with the exact browser origin, without a trailing
slash. Use the same hostname in the Caddy site block.

```dotenv
OPENHOLDEM_PUBLIC_ORIGIN=https://poker.example.com
```

Add the site block from `/opt/openholdem/deploy/Caddyfile` to your Caddy
configuration and replace the example hostname. Then start OpenHoldem and
restart Caddy so it picks up its supplementary group.

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now openholdem
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl restart caddy
```

Visit your HTTPS address to create an account or join as a guest.

## Operate the service

- View startup and shutdown logs with `sudo journalctl -u openholdem -f`.
- Keep `/var/lib/openholdem` across upgrades and back up SQLite while the
  service is stopped. Accounts and saved statistics survive a restart.
  Running tables and unfinished hands live in memory.
- To upgrade, stop OpenHoldem, replace the files in `/opt/openholdem` with the
  new archive, and start OpenHoldem again. Update the installed unit and
  reload systemd if the unit file changed.
- Keep the socket directory accessible only to OpenHoldem and its local proxy.
  The proxy must overwrite `X-OpenHoldem-Client-IP` with the connection's client
  address. The example expects browsers to connect directly to Caddy.

For manual service management, set `OPENHOLDEM_PUBLIC_ORIGIN`,
`OPENHOLDEM_SOCKET` to an absolute path in a private runtime directory, and
`OPENHOLDEM_DB_PATH` to a writable database path. Start with
`./openholdem --server` and send SIGTERM for an orderly stop.
