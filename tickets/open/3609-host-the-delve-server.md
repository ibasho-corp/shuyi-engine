---
id: "3609"
title: "Host the delve server for free: beside trails or on a second always-free VM, Nick's GitHub and Discord OAuth apps, its config and secrets, and the outside watch"
type: infra
milestone: "Engine: examples"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3607", "3608", "2618", "2619", "2638"]
nick_input: setup
completed:
---

# 3609 — Host the delve server for free

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): an always-free
  VM, trails' if delve fits, "if not oracle then what about ec2 or
  something". The decision records: a second Always Free VM on Oracle
  first, then Google Cloud's always-free e2-micro; AWS EC2's free offer
  runs out and is not always free. Anything that costs money waits for
  Nick (2026-11-23).
- 2618 hosts trails on Oracle Cloud Always Free with a reproducible
  setup script, TLS on a Let's Encrypt IP certificate renewed by
  certbot, and a systemd unit; 2619 watches it from outside and opens an
  issue for Nick. 3608 says whether delve fits beside trails.
- Delve also needs two OAuth apps (2634), which only Nick may register.

## Nick input

**Setup** (the agent writes the exact clicks of the day into the
completion notes and the runbook, as 2618 did; these are the steps as
they were known on 2026-11-28, to check then):

1. **GitHub:** Settings → Developer settings → OAuth Apps → New OAuth
   App. Name "delve", the homepage delve's Pages address, the callback
   the agent gives (the server's `/auth/callback` or the Pages
   `auth.html`). Register, then "Generate a new client secret". Put the
   client id in the chat, never the secret: the secret goes on the VM as
   the runbook says.
2. **Discord:** the Developer Portal → Applications → New Application
   "delve" → OAuth2: add the same redirect, copy the client id, reset
   and copy the secret onto the VM the same way.
3. **If 3608 says delve needs its own VM:** on Oracle, create a second
   Always Free VM the way 2618's runbook did the first; if Oracle
   refuses, the agent writes the Google Cloud e2-micro steps then, and
   Nick decides.

## Scope

**In:**
- **Where:** as 3608's answer says: a second service on trails' VM, or
  a second Always Free VM. Before choosing, check each offer's page on
  the day (Oracle's Always Free, Google Cloud's free tier, AWS's free
  plan) and write what each says, dated, in the runbook; anything that
  would cost money stops here with a question to Nick.
- **The redirect:** check whether GitHub and Discord accept the
  server's IP-certificate address as a redirect; if both do, use
  `/auth/callback`; if not, the Pages `auth.html` (2634's second way,
  3607's page).
- **The setup script** (2618's, extended or its sibling): a
  `delve-server` user, `StateDirectory=delve-server`, the binary from
  3606's artifact by id, the config `delve-server.ron`, the secrets in an
  environment file readable by the service alone, a systemd unit with a
  `MemoryMax` from 3608's numbers, certbot's deploy hook reloading it
  too, the firewall's port.
- **United States only** (Nick's decision of 2026-11-28): the production
  `delve-server.ron` sets 2638's `countries` with `allow: ["US"]` and
  `allow_local: false`. A systemd timer fetches DB-IP's *IP to Country
  Lite* once a month (the address its download page gives on the day;
  check its licence again then), writes it beside the old one, and
  reloads the service, which keeps the old table if the new one doesn't
  parse. If the source's terms changed, stop and ask Nick.
- **Backups:** 2637's daily copy stays on the VM; say in the runbook
  that a lost VM loses the world (an example may start over), unless a
  free place for a copy exists on the day (then the runbook says how).
- **The watch:** 2619's check covers delve's `/healthz` and certificate
  too, opening an issue for Nick the same way.
- **The client's `server.ron`** (3607) points at the production
  address; delve's web build on Pages plays online.
- **The runbook:** `deploy/delve/README.md` beside trails' `deploy/trails/README.md` (2618), with a row in `docs/README.md`'s docs
  map, and the operator's commands (2636): how Nick bans a
  character, deletes one, saves, and backs up.

**Out (do not do):**
- Anything that costs money (asks Nick first).
- A domain (2807, parked).
- Reading reports (none exist, Nick's decision).

## Implementation steps

1. Read 2618's and 2619's runbooks and scripts, and 3608's report.
2. Check the free offers and the redirect rule on the day.
3. Ask Nick for the setup steps above.
4. The script, the unit, the config, the secrets, the watch.
5. Deploy; play online from the Pages build with two accounts.
6. The runbook.

## Acceptance criteria

- [ ] Delve's Pages build signs in with GitHub and with Discord and plays
      in the hosted world.
- [ ] `/healthz` is watched by 2619's check, and a stopped service opens
      an issue.
- [ ] The secrets are in no file under git and no log.
- [ ] The production server refuses a non-US connection with `Region`:
      the agent connects through a non-US address if it has one, or else
      shows `/stats`' region count rising after a non-US visit, and says
      which in the completion notes. `systemctl list-timers` lists the
      monthly refresh.
- [ ] The runbook says where it runs, why (3608's numbers), the dated
      free-offer checks, and the operator's commands.
- [ ] The monthly cost is $0, and the runbook says what would change
      that.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- A smoke test after deploy (sign in, make a character, step, chat),
  written as a script in the runbook and run once by the agent.

## Completion notes
