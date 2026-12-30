# Photo hashes and shared-photo penalty

Each image in a DM is hashed twice: SHA-256 of the bytes, and a 64-bit perceptual hash of the image. Two images match when the SHA-256 is equal, or the perceptual hashes differ by 5 bits or less.

Photo Trust: each message with a photo gets a Photo Trust score from 0.00 to 1.00: no shared photo = 1.00, hash seen on 2 distinct sender accounts = 0.60, on 3 or more accounts = 0.20, from a blocked sender = 0.00. No photo = 1.00. The Photo Trust slider (Low = 0.90 ... High = 0.50) sets the cut-off; for this slider only, Low catches more shared photos than High.

Shared photo penalty: when Photo Trust is below the Photo Trust cut-off, the Shared Photo Penalty lowers Profile Trust: a hash seen on 2 distinct sender accounts lowers it by the small penalty; on 3 or more accounts, by the large penalty. A hash from a blocked sender lowers it by the large penalty at once. The penalty values are editable in the GUI.

Image fetch has two modes, set in Settings: Inline (ask for the image URL in the same poll call, cheapest) and Media lookup (separate X media call, logged to the cost table). Images download once per media key. If the fetch fails, the message is processed without the photo.
