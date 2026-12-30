# Photo hashes and shared-photo penalty

Each image in a DM is hashed twice: SHA-256 of the bytes, and a 64-bit perceptual hash of the image. Two images match when the SHA-256 is equal, or the perceptual hashes differ by 5 bits or less.

Shared photo penalty: a hash seen on 2 distinct sender accounts adds a small Tactic penalty; on 3 or more accounts it adds a large one. A hash from a blocked sender gives the large penalty at once. The penalty values are editable in the GUI.

Image fetch has two modes, set in Settings: Inline (ask for the image URL in the same poll call, cheapest) and Media lookup (separate X media call, logged to the cost table). Images download once per media key. If the fetch fails, the message is processed without the photo.
