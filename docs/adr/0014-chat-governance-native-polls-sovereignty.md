# Chat governance: native polls, leverage gate, sovereignty with a kill switch

"Twitch Plays Baseball" could be built as DIY text-vote counting, as
advisory voting that steers the AI's priors, or as a safe-feeling
streamer-veto pipeline. We decided none of those: votes run through **native
Twitch polls** created on the broadcaster's own user grant (identity,
one-vote-per-account, on-stream rendering and moderation are Twitch's, not
re-built badly by us; the API's broadcaster-token constraint makes the
per-channel bridge the natural shape anyway), asked only at **leverage-gated**
decision points plus manual override (≈3–20 polls/game by profile, because
~40 decision points/game would poll about nothing), and **sovereign**:
legal-but-terrible voted calls execute exactly as voted. The streamer's only
control is the kill switch (seat → AI, reversible), never a per-decision
veto; ties go to the seat AI picking among the tied options; silence falls
back to the recorded Fallback Decision.

## Considered Options
- Text-chat `#vote` counting — rejected: re-builds identity, dupe detection
  and moderation as our bug; revisit only as an alternate CommunityAdapter.
- Advisory voting (AI down-weights extreme votes) — rejected: "you voted and
  nothing happened" is the one UX that kills trust in the format.
- Streamer veto window — rejected: quietly converts "chat plays baseball"
  into "chat suggests baseball"; the drama is the product.

## Consequences
- Vote records are **aggregate-only, forever** — no feature may attribute a
  decision to an individual voter (anti-harassment hard rule).
- Every polled outcome is a recorded decision, so spec-003 tape equality
  holds; chat can be dropped mid-window at any moment (Fallback) without a
  broken replay, ever.
