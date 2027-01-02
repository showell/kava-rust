# Soccer Scene 1 Tactical Playbook (Pre-Kick Box Jostle)

Concise local player instincts and broadcast camera principles distilled from design review.
Every simulation behavior in `soccer/` should trace back to these principles rather than
hardcoded choreography.

## 1. Starting Arc & Player Personalities
- **17-player corner setup (8 KVA vs 9 CPP)**: 7 box attackers + corner taker vs 7 man-to-man
  markers + 1 lone central zonal sweeper (`ZonalA`) + goalkeeper (`Keeper`).
- **Wide, deep staggered attacking arc**: Attackers start spread widely across the penalty
  area (`x ~ -10.4..+8.8 m`) and deeper off the goal (`z ~ 9.8..17.6 m`) so the box has real
  runway; **nobody camps stationary on the goal line** (where any corner delivery arrives awkwardly
  behind them).
- **Troublemaker (`Screener`)**: Starts wide off the near-side 6-yard corner (`z ~ 4.4 m`), cuts
  across the front of the goal to screen the goalkeeper and central zonal sweeper's sightlines,
  then loops back out to a playable spot facing the corner kicker (never stuck in no-man's-land).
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
  - **Real physical contact & emphatic push-offs (no invisible force-field)**: Players battle
    genuinely chest-to-chest / shoulder-to-shoulder (`~0.42 m` body contact; only true torso
    interpenetration `< 0.38 m` is prevented) and defenders mark tight (`0.48–0.76 m`). Push-offs
    only fire at true close contact (`< 0.80 m`) with full two-handed chest drive (`0.58 m` arm
    reach) — strong enough to nearly knock the opponent over (`-26°` backward stumble, knees
    buckling, arms windmilling) while launching the pusher off in the opposite direction!
  - **Velocity-aware perception**: Players perceive both where other players are and **which way
    they are moving** (`seen(...).vel`). Pickers lead a moving defender's path to intercept and
    sneaky-nudge him rather than treating him as a stationary cone; teammates sidestep each
    other's predicted path; defenders anticipate their mark's direction slightly.
  - **Hold wide-open gold (don't run back into traffic)**: If an attacker breaks wide open
    (`>= 3.2 m` from the nearest defender in a prime attacking zone), he **owns and holds that
    pocket** poised for the delivery rather than abandoning it to run back into a crowd — only
    relocating again if a defender actually notices him and closes him down.
  - **Late phase** (as the Taker nears the corner arc): shifts to **open-space seeking** —
    maximizing separation from defenders *and* teammates (avoiding redundant clustering) near
    each attacker's build-ideal depth from goal.

## 3. Defending Reactions & Communication
- **Man-markers try NOT to switch**: Defenders fight through screens to stick with their
  original mark. Only when genuinely beaten by a clean pick do they quickly pick up **somebody**
  (usually the picker who screened them), creating organic botched-switch moments.
- **Lone central zonal sweeper (`ZonalA`) & Keeper**: Hold the 6-yard zone / goal mouth and scan
  actively with their heads.
- **Sightline push**: If an attacker steps into `ZonalA` or the keeper's sightline to the corner,
  they push him out of the way.
- **Pointing alert & defensive scramble**: If an attacker slips free / goes unguarded (e.g. after
  a clean pick), the goalkeeper or `ZonalA` points directly at him, looks straight at him, and
  `ZonalA` steps out goal-side to shrink the lane while the beaten marker recovers.

- **Athletic motion & arm swing**:
  - Players lean forward into accelerations/sprints and bank laterally into turns, with a bent-knee
    athletic stance and heel-kick stride recovery.
  - When moving forward, **arms swing cleanly in a backward/forward (sagittal) plane** beside the
    ribcage — elbows stay tucked rather than bowing awkwardly outward sideways (arms only flare
    slightly when genuinely knocked off balance).

## 4. Asymmetric Head Survey
- **Attackers**: Even while jogging wide arcs away from goal, attackers keep their head scanning
  the **live penalty box, open pockets, partners, and corner** — never staring away into empty
  midfield or letting a dummy look target twist their feet/torso toward the goal line.
- **Defenders**: Focus on the closest man with more frequent glances toward the corner/ball so
  they are never surprised by a quick delivery; when not in full chase, keep their head on a
  swivel.

## 5. Broadcast Cameras
- All live angles use a natural **gentle `-19°` to `-25°` TV pitch** from higher up and further
  back (never a steep `-41°` drone tilt):
  1. **`High Corner`** *(default)*: High on the side **opposite** the corner taker looking
     diagonally across the box toward the goal and the far corner flag so the kick will curve
     inward toward both the goal and the audience; starts framed on the box jostle and **smoothly
     zooms out** as the taker nears the arc so all 17 players fit on screen.
  2. **`Main TV`**: High midfield-side wide broadcast view looking toward the goal mouth.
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
