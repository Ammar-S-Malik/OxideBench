# Implementation plan: multi-sport video biomechanics and injury-risk flags

This plan is built on the research report in
[reports/Multisport video injury risk tracking.md](reports/Multisport%20video%20injury%20risk%20tracking.md),
with source notes in [research_notes/](research_notes/). Numbers quoted below come from that report.

## 1. What we are building, and what we are not

**Building:** a video-first system that, for any supported sport, measures joint angles, centre of mass,
speed and acceleration, weight distribution (and, for surfing, an estimated front/back board-load split),
counts high-risk exposures (landings, cuts, sprints, tackles, throws, aerials), and raises
**evidence-graded movement-quality flags** for a coach, physio or athlete to review.

**Not building (yet):** an "injury predictor" that outputs a percentage chance of injury. The research is
clear that this cannot be done accurately today:

- The largest prospective cohorts (710 and 880 athletes) found video-measured knee valgus separated future
  ACL injuries at roughly chance level (AUC 0.43-0.6).
- A review of 204 injury-prediction models found none externally validated and only 7% reporting calibration.
- Honest, externally validated performance should be expected around AUC 0.6-0.7.

"Strong and thorough guesses" therefore means three things in this plan:

1. **Measure accurately**, and attach a real error bar to every number.
2. **Flag only what the evidence supports**, and say how strong that evidence is.
3. **Prove it**: validate every measurement and every model against ground truth, and report calibration,
   not just "accuracy".

## 2. Architecture

Four layers with explicit contracts between them, because each one is validated differently.

```
 video (drone / broadcast / phone / multi-cam)
        |
 [1] Perception      detect -> track + re-ID (+ jersey OCR) -> 2D pose (133 kp) -> 3D body mesh -> world grounding
        |              every keypoint: confidence; every frame: view angle, athlete pixel height, blur, occlusion
        v
 [2] Biomechanics    skeleton fit -> joint angles, CoM, speed/accel, jump height, weight split, events
        |              every metric: Monte Carlo interval from keypoint confidence + per-setup error profile
        v
 [3] Risk            (a) evidence-graded rules  (b) within-athlete change detection  (c) time-to-event model
        |              outputs: tiered flags + reason + evidence grade + measurement confidence
        v
 [4] Reporting       annotated video, per-session report, athlete timeline, team dashboard
```

A separate **validation programme** runs alongside all four layers from day one (section 6).

### 2.1 Perception stack (defaults, from the research)

| Layer | Default | Upgrade / alternative | Constraint |
|---|---|---|---|
| Detection + 2D pose | RTMDet/RTMO + RTMW (133 keypoints incl. feet), Apache-2.0 code | Sapiens2 (308 kp, 4K) for drone and wide broadcast crops | Check weight and training-data licences. Avoid AGPL YOLO-pose unless we buy a licence |
| 3D mesh per frame | SAM 3D Body / Fast SAM 3D Body (MHR body model) | CameraHMR, HMR2.0 (SMPL) | SMPL/SMPL-X forbids commercial training without a Meshcapade licence (about EUR 2-10k/yr) |
| World grounding (moving camera) | GVHMR- or TRAM-style, retrained on MHR or Anny | PromptHMR-Vid | World-frame error is 70-200+ mm; trust local joint angles more than global position |
| Multi-person identity | Detector + SORT-family tracker + appearance re-ID + jersey-number OCR | Vision-language prompting for jersey and role | Long-term identity matters more than minimap accuracy |
| Skeleton fit | OpenSim scaling via Pose2Sim / OpenCap tooling | OpenCap Monocular for single-phone screening | Out-of-distribution movements need retraining |

**Licence gate:** before any training run, confirm the licence texts for RTMW weights, Sapiens2, SAM 3D Body,
MHR and Anny. Decide the body model once; changing it later invalidates every downstream trained model.

### 2.2 Capture guidance per setting

| Setting | Recommended capture | Expected joint-angle quality |
|---|---|---|
| Controlled screening (gym, court) | 2+ synced, calibrated phones, 120-240 fps, fast shutter | About 3-6 deg sagittal lower limb; hip flexion and transverse weaker |
| Team-sport match / practice | Broadcast or tactical cam, 1080p minimum (4K for wide shots) | Lower; frontal-plane flags only when view is near-frontal |
| Surfing | Oblique / side drone angle (not straight down), 4K, 60+ fps, plus beach cam | Unvalidated; this is our research contribution |

The frame-rate and resolution figures are engineering inferences; no controlled study has measured how they
affect joint-angle error. We will measure it ourselves (section 6).

## 3. Biomechanics layer

| Output | Method | Honest accuracy target | Notes |
|---|---|---|---|
| Joint angles | Fitted skeleton, per frame | 3-6 deg (multi-cam, sagittal) | Suppress frontal-plane metrics unless view is near-frontal |
| Centre of mass | Segment-weighted (de Leva tables) on the fitted skeleton | cm-level position | Differentiated CoM is noisy (14-36% g even with markers); filter heavily |
| Speed / acceleration | Field/court homography from line detection; drone telemetry or board length as scale on water | Broadcast benchmark: 0.34-2.38 m/s RMSE | Smooth before differentiating; report over windows of 0.5 s or more |
| Jump height | Flight time **and** CoM displacement, cross-checked | Drop jump r = 0.99 vs force plate (phone apps) | Flag disagreement between the two methods |
| Weight distribution | Lever rule from CoM and foot contacts in quasi-static phases | Unvalidated; validate against insoles | Underdetermined in dynamic double support; mark as low confidence there |
| Surf board load | Front/back load split along board axis from CoM and foot positions | Unvalidated; validate against a temporary FSR deck pad | Call it "estimated front/back load split", never "pressure" |
| Ground reaction force, joint moments | OpenCap-style muscle-driven simulation, batch only | GRF about 6% body weight; moments 1.2% BW x height | About 35 min per trial; peak impacts biased low; use for trends, not absolute thresholds |

Every metric carries an interval computed by Monte Carlo: resample keypoints from their confidence and the
per-setup error tables from validation, re-run the metric, report the spread.

## 4. Risk layer

### 4.1 Tier A: evidence-graded rules

Each rule produces a continuous contribution (not a hard yes/no) and is tagged with its evidence grade.

| Sport / injury | Rule input | Evidence grade |
|---|---|---|
| ACL (soccer, basketball, football) | Knee collapse via knee-to-ankle separation ratio (KASR), not raw 2D FPPA | Low: prospective but failed in large cohorts |
| ACL | Low knee/hip flexion at landing (stiff landing) | Low-moderate (AUC about 0.6) |
| ACL, in-game | Lateral trunk lean plus perturbation before plant / cut | Video-of-injury association |
| Hamstring (field sports) | Sprint Mechanics Assessment Score components: pelvic tilt, trunk side-bend, overstride | Moderate (prospective, IRR 1.33 per point) |
| Patellar tendinopathy (basketball, volleyball) | Ankle dorsiflexion below 36.5 deg | Moderate, limited replication |
| Throwing elbow / shoulder | Trunk rotation before front-foot contact; arm position at foot contact; throw counts | Low-moderate |
| Quarterback shoulder | Hits while throwing (82% of QB shoulder injuries are contact) | Epidemiology: count exposure |
| Concussion (tackling) | Head-down / head-in-front tackler posture; tackle height | Strong association (rugby, OR 40.5 head-down) |
| Surf knee | Valgus, deep knee flexion and lateral trunk shift on landing; aerial count | Extrapolated, unvalidated |
| Surf back / shoulder | Lumbar extension in paddling and pop-up; paddle volume | Epidemiology only |
| Lumbar stress (bowling, rotation sports) | Shoulder counter-rotation above 30 deg plus 7-day volume | Moderate (cricket) |

Not video-detectable and therefore not flagged: most groin risk and most ankle-sprain risk (strength and
prior injury dominate).

### 4.2 Tier B: within-athlete change detection

- Build a per-athlete, per-movement baseline (for example the first N clean sessions).
- Run EWMA / CUSUM control charts or a hierarchical Bayesian model per metric.
- Flag only changes larger than that athlete's **minimum detectable change**, computed from the measurement
  error for that camera setup. This separates real change from pose-estimation noise.
- Fatigue signal: reduced hip and knee flexion at initial contact late in a session.

### 4.3 Tier C: time-to-event model (only once data exists)

- Penalised Cox or shared-frailty model with time-varying covariates.
- Inputs: **injury history** (the strongest single predictor; prior ACL raised risk 3.8x), video-derived
  exposure counts as separate acute and chronic covariates, Tier A and B features.
- Never use the acute:chronic workload ratio as a threshold; it is mathematically coupled and discredited.
- Benchmark against plain logistic regression (it matched ML in many head-to-head studies).
- Validate with athlete-split and time-split forward chaining, then on a different team or season.
- Report AUC, PR-AUC, calibration slope and intercept, Brier score, net benefit and alerts per true injury,
  following TRIPOD+AI.
- Recalibrate per sport and level.

### 4.4 What the user sees

Until Tier C passes external validation, the UI shows tiers, not percentages:

- **Worth a look**: a rule fired, with the reason and its evidence grade.
- **Notable change from your baseline**: a Tier B change beyond the minimum detectable change.
- Every flag shows measurement confidence and links to the video moment.

## 5. Sport modules

The core pipeline is shared. Each sport is a plugin that supplies:

- event detectors (landing, cut, sprint, tackle, throw, pop-up, bottom turn, aerial, paddle);
- the field / court / water geometry used for speed;
- the rule set from section 4.1 with sport-specific weights;
- exposure counters;
- fine-tuning data and validation results.

Rollout order, chosen by evidence strength and capture difficulty:

1. **Basketball / jump-landing screening** (controlled, best evidence, easiest capture)
2. **Soccer** (sprints, cuts, hamstring score, pitch homography)
3. **American football** (tackle posture, QB throw and hit counts; football-specific weights must come from our own data)
4. **Surfing** (drone + beach cam, board-load split; the open market and our research contribution)
5. Others via the plugin interface (volleyball, rugby, baseball/cricket throwing, running)

## 6. Validation programme (runs from day one)

| What | Ground truth | Output |
|---|---|---|
| Joint angles per sport and movement | Marker mocap, or 2-camera OpenCap as reference | Per-joint, per-plane, per-view bias and SD tables |
| Effect of fps, resolution, view angle | Same trials re-captured at varied settings | Capture spec backed by our own data |
| Weight split | Pressure insoles (for example Moticon) | Agreement for trends (insoles under-read fast impacts) |
| Surf board load | Temporary FSR deck pad (sealed; expect sensor failures in salt water) | First published video-vs-deck-pad comparison |
| Surf speed | GPS watch / board-mounted GPS | First published drone-video-vs-GPS comparison |
| Field speed | Local positioning system or multi-cam reference | Instantaneous speed and acceleration error |

- Pre-register validation studies.
- The bias and SD tables feed the Monte Carlo interval engine directly.
- Collect fine-tuning data under the same protocol; sport-specific fine-tuning cut 3D error from 214 mm
  to 65 mm in AthletePose3D.

## 7. Data model and governance

- From release 1, record **injury history, return-to-play phase and exposure minutes** per athlete. Without
  these, a time-to-event model can never be built.
- Store derived keypoints rather than raw video where possible.
- Explicit consent, access and deletion rights (GDPR Article 9 likely applies to health inferences).
- Contractually bar use of the data in selection or contract decisions (as the NFL, NBA and MLB labour
  agreements do).
- Product language: "movement quantification and load flags for practitioner review". No diagnosis or
  injury-prevention claims (FDA general-wellness guidance, EU MDR intended-purpose rule).

## 8. Proposed repository layout

```
biomech/
  perception/      detection, tracking, re-ID, jersey OCR, 2D pose, 3D mesh, world grounding
  biomechanics/    skeleton fit, angles, CoM, speed, jump, weight split, kinetics batch job
  uncertainty/     per-setup error tables, Monte Carlo interval engine
  risk/
    rules/         evidence-graded rules, each with its citation and grade
    baseline/      control charts, Bayesian within-athlete models
    survival/      time-to-event models and calibration reports
  sports/          basketball/, soccer/, football/, surf/ plugins (events, geometry, rules, exposure)
  reporting/       annotated video, session report, dashboards
validation/        protocols, sync tooling, analysis notebooks, published error tables
data/              schemas for athletes, sessions, injuries, exposure (no raw data in git)
tests/
```

## 9. Milestones

| # | Milestone | Done when |
|---|---|---|
| M0 | Licence review and body-model decision | Written decision on RTMW / Sapiens2 / SAM 3D Body / MHR / SMPL usage |
| M1 | Single-clip pipeline | One video in -> tracked athletes, 2D + 3D pose, joint angles, annotated video out |
| M2 | Biomechanics + uncertainty | CoM, speed, jump height, weight split, each with an interval; unit tests on synthetic motion |
| M3 | Basketball / landing module + first validation study | Drop-jump and cut metrics validated against a reference; error tables published in `validation/` |
| M4 | Rules + baseline flags | Tier A and B flags with evidence grades, shown in a session report |
| M5 | Soccer and football modules | Pitch homography speed, sprint score, tackle posture, exposure counts |
| M6 | Surf module | Drone pipeline, board-load split, deck-pad and GPS validation |
| M7 | Time-to-event model | Trained on collected injury and exposure data; externally validated and calibrated before any percentage is shown |

## 10. Open questions

- Which body model can we legally use commercially (SAM 3D Body / MHR vs Meshcapade SMPL licence)?
- Do we have access to a mocap lab or force plates for M3, or do we use two-camera OpenCap as the reference?
- Which athletes or teams will provide video, injury history and consent for validation and for Tier C?
- Is the first product for individual athletes, coaches, or clubs? This decides offline vs cloud processing.
