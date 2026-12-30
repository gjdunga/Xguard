# Scoring with 0.00-1.00 scores, three sliders and two profile numbers

Each message gets a Scam Score from 0.00 to 1.00. Three Threshold Sliders (Low = 0.90, Semi Low = 0.80, Medium = 0.70, Medium High = 0.60, High = 0.50) control the path: the Rules slider is the cut-off for a rules-only scam verdict; the AI slider is the cut-off for asking the AI Provider for a score; the Final slider compares the Sender Average (running average of that sender's message scores) to let a message through or not.

Profile Trust is a separate 0.00-1.00 number built from visible facts (verified, account age over 1 year vs under 3 months, followers, image, bio) plus Tactic Rules (notable-person names, scam name words, adult pitches, flattery). Trust lowers the Scam Score. The Whitelist bypasses the cap and the Rules.

When the AI scores a message, that cleaned text and score become a Learned Rule. Learned rules run before the AI.
