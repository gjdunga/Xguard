# XGuard

Desktop app that reads incoming X direct messages, scores them for scam risk, replies to real people, and blocks or holds scammers.

## Language

**Scam Score**:
The number from 0.00 to 1.00 that XGuard gives to one message. 1.00 is a confirmed scam.

**Score Band**:
One of five named levels — Low, Semi Low, Medium, Medium High, High — that a Threshold Slider can be set to.

**Threshold Slider**:
A setting that picks a Score Band for one decision point. There are four: Rules, AI, Final (Sender Average), and Photo Trust.

**Rule**:
A check on message text or profile facts that gives a **Scam Score**. Rules run before the **AI Provider**.

**Learned Rule**:
A **Rule** made from a message the **AI Provider** has already scored.

**AI Provider**:
A configured AI service that scores or drafts text. It has a name, a protocol, an address, a model, and a key.

**Whitelist**:
The list of usernames you trust by hand. A sender on the Whitelist is not capped and is not blocked by the Rules.
_Avoid_: Allowlist, trusted list

**Profile Trust**:
A **Scam Score** turned around, from 0.00 to 1.00, built from facts about the profile (verified status, account age, followers, profile image, bio) and lowered by **Tactic Rules**. High trust lowers the **Scam Score** of the sender's messages by up to 0.30.

**Sender Average**:
The running average of the **Scam Score** of every message from one sender. The Final slider compares it to its cut-off.

**Tactic Rule**:
A **Rule** group that looks for known scam tricks: famous-person impersonation, adult-site pitches, "official" or "backup" account names, and similar.

**Notable Person List**:
The editable list of names of public people (actors, musicians, adult performers, politicians) used by **Tactic Rules**. It can be exported to and imported from CSV.

**Provider Mode**:
How XGuard chooses an **AI Provider** among several: Failover, Round robin, or Every N calls.

**Photo Hash**:
The pair of fingerprints kept for an image in a DM: a SHA-256 of the bytes and a 64-bit perceptual hash. Two images match when the SHA-256 is equal or the perceptual hashes are near.

**Photo Trust**:
A number from 0.00 to 1.00 for one photo in a message, built from how many accounts share it: no shared photo = 1.00, two accounts = 0.60, three or more accounts = 0.20, a photo from a blocked sender = 0.00. A message with no photo has Photo Trust 1.00. The **Photo Trust** **Threshold Slider** sets its cut-off; below the cut-off, the **Shared Photo Penalty** applies.

**Shared Photo Penalty**:
A **Tactic Rule** that lowers **Profile Trust** when one **Photo Hash** appears on two or more accounts and the **Photo Trust** is below the **Photo Trust** cut-off.

**Schema Version**:
The number in the database that records its shape, so pending upgrades can run in order without losing data.

**Update Repository**:
The GitHub repository XGuard checks for new releases and for the **Notable Person List**. It can be changed in Settings.
