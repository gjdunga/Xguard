# Scoring with 0.00-1.00 scores, four sliders and two profile numbers

Each message gets a Scam Score from 0.00 to 1.00. Four Threshold Sliders (Low = 0.90, Semi Low = 0.80, Medium = 0.70, Medium High = 0.60, High = 0.50) control the path: the Rules slider is the cut-off for a scam verdict (rules-only, or the higher of rules and AI score); the AI slider is the cut-off for asking the AI Provider for a score; the Final slider compares the Sender Average (running average of that sender's message scores) to let a message through or not; the Photo Trust slider is the cut-off for the Shared Photo Penalty (for this slider only, Low catches more shared photos and High catches fewer).

Profile Trust is a separate 0.00-1.00 number built from visible facts (verified, account age over 1 year vs under 3 months, followers, image, bio) and lowered by Tactic Rules (notable-person names, scam name words, adult pitches, flattery, shared photos). Trust lowers the Scam Score: final score = clamp(Rule points − trust × 0.30), so full trust lowers the score by up to 0.30 and never below 0.00. The Whitelist bypasses the cap and the Rules.

Photo Trust is a separate 0.00-1.00 number for one photo: no shared photo = 1.00, two accounts = 0.60, three or more = 0.20, from a blocked sender = 0.00, no photo = 1.00. If it is below the Photo Trust slider cut-off, the Shared Photo Penalty lowers Profile Trust.

When the AI scores a message, that cleaned text and score become a Learned Rule. Learned rules run before the AI.
