# XGuard

XGuard is a small Rust tool that watches your X direct messages. It replies to real people with a short, safe reply. It blocks scammers and holds strangers for review after a small cap. It stores everything in a local SQLite file and exports a report pack that you attach to a manual report in the X app.

X's API does not have a report endpoint. XGuard never scripts the X website. You report each scammer in the X app yourself.

## Build

```sh
cd XGuard
cargo build --release
```

The binary is `target/release/xguard.exe` (on Windows) and `target/release/xguard` (on Linux or macOS).

## Setup

Set these environment variables. Never commit keys or tokens.

| Variable | Required | Notes |
| --- | --- | --- |
| `X_USER_ACCESS_TOKEN` | yes, for `run` | X OAuth 2.0 user access token. Scopes: `dm.read`, `dm.write`, `users.read`, `block.write`, `tweet.read`. |
| `X_USER_ID` | yes, for `run` without `--dry-run` | Your numeric X user ID. Needed for block calls. |
| `FREEBUFF_API_KEY` | no | Freebuff Developer API key from `https://freebuff.com/account/api`. Without it, XGuard uses semi-canned rules replies. |
| `FREEBUFF_MODEL` | no | Default `gpt-4o-mini`. |
| `FREEBUFF_BASE_URL` | no | Default `https://freebuff.com/api/v1/paid`. |
| `XGUARD_DB` | no | SQLite file. Default `xguard.db`. |

## Use

```sh
xguard draft "hello, can you help me?"     # Try a draft with no X calls
xguard run --dry-run --once                # One poll: read and draft, send nothing
xguard run --dry-run                       # Poll every 60 seconds, send nothing
xguard run --once                          # One real cycle
xguard run                                 # Poll every 60 seconds (default)
xguard run --interval 120                  # Poll every 120 seconds
xguard allow @alice                        # Never cap or block this username
xguard allowlist
xguard review                              # Senders held for manual review
xguard blocked                             # Senders blocked by XGuard
xguard cost                                # Total X API cost so far
xguard report 123456789 --out reports      # Write report pack for sender ID 123456789
```

Start with `--dry-run`. Check the output and the database before you turn it on for real.

## What the engine does

For each returned DM event:

1. It bills the read cost: DM event read, plus a user read on the first message from a sender.
2. It ignores your own messages and any event ID it has already seen.
3. It scores the sender and text (see below). It stores the message.
4. It skips senders you have blocked.
5. If the sender writes an opt-out word such as "stop", "unsubscribe", or "stop messaging", XGuard marks them, sends one short acknowledgement, and never replies to them again.
6. Otherwise it decides:
   - **Scam** (score at or above 5): block the sender (unless dry-run) and send no reply. Cost: block.
   - **Stranger cap**: auto-reply 3 times, then hold the sender for review. Allowlisted users get 20 replies, then hold.
   - **Reply**: get a draft from Freebuff AI if configured. If the draft has a link, an off-X invite, or fails, use a rules reply. Send it (unless dry-run).

Every read, send, and block adds to the cost log, in micro-dollars (1 USD = 1,000,000).

## Scoring

Text signals:

| Signal | Points |
| --- | --- |
| Asks for money, gift cards, or codes | +5 |
| Crypto pitch (bitcoin, USDT, investment, etc.) | +3 |
| Claims to be X support, staff, or "verification team" | +3 |
| Asks to move to Telegram, WhatsApp, or another app | +2 |
| Contains a link | +1 |
| Urgency ("urgent", "act now", "account locked") | +1 |

Profile signals:

| Signal | Points |
| --- | --- |
| Account under 30 days old | +2 |
| Fewer than 10 followers | +1 |
| No profile image | +1 |
| Empty bio | +1 |
| Verified account | -2 |

Score 5 or more = scam.

## Cost table (X pay-per-use, per UTC day, deduplicated)

| Item | Cost |
| --- | --- |
| Send DM | $0.015 |
| Read DM event | $0.010 |
| Read user | $0.010 |
| Block user | $0.015 |

The Freebuff Developer API is prepaid separately. Check your balance at `freebuff.com/account/api`.

## Report a scammer

1. Run `xguard report <sender_id>`. This writes `report-<username>-<id>.md` and `.json` to `reports/`.
2. Open X, open the scammer's profile, and choose **Report**.
3. Pick the reason from the suggested reason in the report pack.
4. Attach or paste the report pack as evidence.
5. Add the sender ID to your notes. XGuard does not call any report API.

## Tests

```sh
cargo test
```

The tests use fake X and AI backends. They do not touch the network.
