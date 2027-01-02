# Soccer Scene 1 Tactical Playbook (Pre-Kick Box Jostle)

Concise local player instincts and broadcast camera principles distilled from design review.
Every simulation behavior in `soccer/` should trace back to these principles rather than
hardcoded choreography.

## 1. Starting Arc & Player Personalities
- **Staggered attacking arc**: Attackers start spread in a staggered arc across the 18-yard
  box; **nobody camps stationary on the goal line** (where any corner delivery arrives awkwardly
  behind them).
- **Troublemaker (`Screener`)**: Starts near the near-side 6-yard front edge, cuts across the
  front of the goal to screen the goalkeeper and post defenders' sightlines, then loops back
  out to a playable spot facing the corner kicker (never stuck in no-man's-land).
- **Build-driven preferred depth**:
  - Quicker attackers (`Decoy`, `FarRunner`, `EdgeHome`) prefer starting/settling **further
    from goal**, expecting to burst onto the ball.
  - Bigger, stronger, slower attackers (`Scorer`, `Screener`) seek spots **closer to goal**
    and establish position with strength rather than speed.

## 2. Attacking Moves & Natural Buildup (No Ping-Pong Loops)
- **Driven by the Taker's walk** (no clock cues):
  - **Early phase** (Taker still walking up): **pick-and-exchange** moves come first to
    disorient the defense. Idle attackers pair with their nearest idle teammate, excluding
    their previous partner so nobody falls into a back-and-forth loop.
  - **Lure-and-dart deception**: An attacker may slowly **lure** his defender **toward the
    corner** (`+X`), then **dart away from the corner** (`-X`) into open grass.
  - **Big curved arcs (not loops)**: Unpartnered attackers jog a wide curved arc to relocate
    to a **new open pocket**, not back to where they started.
  - **Late phase** (as the Taker nears the corner arc): shifts to **open-space seeking** —
    maximizing separation from defenders *and* teammates (avoiding redundant clustering) near
    each attacker's build-ideal depth from goal.

## 3. Defending Reactions & Communication
- **Man-markers try NOT to switch**: Defenders fight through screens to stick with their
  original mark. Only when genuinely beaten by a clean pick do they quickly pick up **somebody**
  (usually the picker who screened them), creating organic botched-switch moments.
- **Zonal defenders & Keeper**: Hold their zones and scan actively with their heads.
- **Sightline push**: If an attacker steps into a zonal defender's or keeper's sightline to
  the corner, they push him out of the way.
- **Pointing alert**: If a quick attacker slips free / goes unguarded (e.g. after a botched
  switch), the goalkeeper or a zonal defender points directly at the open attacker to alert
  teammates.

## 4. Asymmetric Head Survey
- **Attackers**: Mostly probe for open space and pick partners, with occasional glances toward
  the corner.
- **Defenders**: Focus on the closest man with more frequent glances toward the corner/ball so
  they are never surprised by a quick delivery; when not in full chase, keep their head on a
  swivel.

## 5. Broadcast Cameras
- All live angles use a natural **gentle `-19°` to `-25°` TV pitch** from higher up and further
  back (never a steep `-41°` drone tilt):
  1. **`High Corner`** *(default)*: High above/behind the corner-kick side looking diagonally
     into the box toward the goal + end-stand; starts framed on the box jostle and **smoothly
     zooms out** as the taker nears the arc so all 13 players (including the kicker) are on
     screen right before the kick.
  2. **`Main TV`**: High sideline main-stand wide match shot (pitch horizontal).
  3. **`Behind Goal`**: Upper-deck high behind-the-goal tactical view.
  4. **`Star Iso (#9)`**: Dedicated tighter replay cameraman tracking `Scorer` #9.

## 6. How Emergent Play Leads to a Goal (Scene 2+ Delivery & Header)
- **Honest simulation first**: The play unfolds organically — in early iterations a defender or
  the goalkeeper may legitimately get to the ball first until the kicker's read and attacking
  spacing are tuned.
- **Three realistic attacking advantages** (never scripted teleporting):
  1. **The kicker reads the box**: The corner taker sees the live jostle, identifies the
     attacker with the biggest advantage (open lane, momentum, separation), and delivers the
     ball into a space where that attacker can arrive first (ideally for a header).
  2. **Defense off-balance**: Picks, lure-and-darts, and reaction lag leave defenders leaning
     the wrong way or recovering a beat late when the ball is struck.
  3. **Physical edge**: Target attackers have modest, realistic athletic advantages (leap,
     reach, strength, acceleration) when contesting the ball in the air.
