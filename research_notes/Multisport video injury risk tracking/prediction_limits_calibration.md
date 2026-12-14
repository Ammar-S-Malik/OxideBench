# Methodological limits of sports injury prediction, and best practices for strong, calibrated, honest risk estimates

Scope: why injury prediction is hard, what accuracy is realistic, and statistical/ML practices for a video-based injury-risk flagging system. Research done December 2026; years of publication given for each source. A few claims come from search-result abstracts rather than full texts; those are flagged.

## 1. Why screening and prediction fail: Bahr 2016, the complex-systems view, and the ACL / knee-valgus debate

### Takeaway
A statistically significant risk factor is not the same as a useful predictor. Injured and uninjured athletes' scores overlap heavily, so single-test screens reach AUCs of about 0.5–0.6. The one widely cited exception (Hewett 2005, KAM: 78% sensitivity / 73% specificity, about 9 injuries) failed to replicate in much larger elite cohorts (Krosshaug 2016; Nilstad/Petushek 2021). A video system should not claim to predict ACL or other injuries from movement screens.

### Cited Findings
- **Bahr (2016, BJSM 50(13):776–80)**, "Why screening tests to predict injury do not work—and probably never will…". Validating a screening test takes three steps: (1) a strong prospective association between the marker and injury, (2) adequate test properties (sensitivity, specificity) in relevant populations, and (3) an RCT showing that targeting high-risk athletes beats giving everyone the program. No sports-injury screening test has adequate test properties. Continuous test scores overlap heavily between groups, so tests associated with injury can explain causes but are unlikely to predict it accurately. No intervention study supports screening. — [PubMed 27095747](https://pubmed.ncbi.nlm.nih.gov/27095747/); [BJSM full PDF](https://bjsm.bmj.com/content/early/2016/04/25/bjsports-2016-096256.full.pdf)
- Counterpoints in BJSM argue that screening still matters for the individual (positive predictive value, the prevention paradox), while accepting that individual tests lack clinical utility. They also argue that single-snapshot screening understates value, because test results fluctuate with training and match load. — [BJSM response 2016 (096388)](https://bjsm.bmj.com/content/early/2016/07/07/bjsports-2016-096388.full.pdf) (seen via search summary only)
- **Bittencourt et al. (2016, BJSM 50(21):1309–14)**: sports-injury research has relied on reductionism and linear causality. Injury emerges from interactions in a "web of determinants", not from isolated risk factors. They propose moving "from risk factor identification to injury pattern recognition" (risk profiles). — [BJSM abstract](https://bjsm.bmj.com/content/early/2016/07/21/bjsports-2015-095850.abstract); [later figure adaptation, Frontiers Physiol 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6579554)
- **Hewett et al. (2005, AJSM 33(4):492–501)**: 205 female athletes were screened preseason with 3D drop-jump analysis. Knee abduction moment (KAM) predicted ACL injury status with 78% sensitivity and 73% specificity. The injured group is about 9 athletes (205 minus the 196 uninjured). Injured athletes had about 2.5× greater KAM and 20% higher GRF. — [ISB 2005 abstract](https://media.isbweb.org/images/conf/2005/abstracts/0983.pdf); [summary via PMC4019975](https://pmc.ncbi.nlm.nih.gov/articles/PMC4019975)
- A later Hewett-group cohort: knee abduction angle at initial contact classified ACL injury status with 78% sensitivity and 83% specificity at a 4.6° threshold. — [PMC4019975](https://pmc.ncbi.nlm.nih.gov/articles/PMC4019975)
- **Krosshaug et al. (2016, AJSM)**: 710 Norwegian elite female soccer and handball players (782 tested), 3D vertical drop jump, 42 new noncontact ACL injuries (12 in previously injured players). Only medial knee displacement was associated with risk (OR 1.40 per SD, 95% CI 1.12–1.74). Its ROC AUC was 0.6 ("poor-to-failed"). Among the 643 players without a previous injury, no VDJ variable was associated with injury. Previous ACL injury carried RR 3.8. Conclusion: VDJ tests cannot predict ACL injury in this population. — [Krosshaug 2016, NIH Brage repository](https://nih.brage.unit.no/nih-xmlui/handle/11250/2394616); [scholars.ln.edu.hk record](https://scholars.ln.edu.hk/en/publications/the-vertical-drop-jump-is-a-poor-screening-test-for-acl-injuries-/)
- **Nilstad et al. (2021, Sports Biomechanics 22(1):65–79)**, "Kiss goodbye to the 'kissing knees'": 880 elite female handball and football athletes (722 uninjured and 56 non-contact ACL injuries analysed). 2D video of frontal-plane knee and hip motion in a single-leg squat and a VDJ did not differ between groups and could not discriminate them. The authors say it should not be used for screening. This is directly relevant to video-based systems. — [Kiss goodbye record](https://scholars.ln.edu.hk/en/publications/kiss-goodbye-to-the-kissing-knees-no-association-between-frontal-/); [Taylor & Francis](https://informahealthcare.com/doi/abs/10.1080/14763141.2021.1903541)
- **Petushek, Nilstad et al. (2021, JOSPT 51(7):372–378)**: trained physical therapists visually rated real-time drop jumps and single-leg squats in 880 elite female athletes. There were 65 noncontact ACL injuries, and AUCs were 0.43–0.54 (no to poor prognostic accuracy). — [MTU Digital Commons](https://digitalcommons.mtu.edu/michigantech-p/15105) (via search summary)
- Mørtvedt et al. (2019): assessors visually rating drop-jump videos predicted no better than chance. — [via search summary, core.ac.uk](https://core.ac.uk/download/475633509.pdf)
- Divergent evidence in younger populations: a 2018 2D study in female high-school athletes reported dynamic knee valgus as a potential risk factor. Population and age may matter. — [PMC7029251](https://pmc.ncbi.nlm.nih.gov/articles/PMC7029251) (via search summary)

### Inferences
- The best-replicated finding is that frontal-plane knee kinematics in screening tasks discriminate injury at about chance level (AUC 0.43–0.6) in elite adult female cohorts. The early positive result rested on very few events (about 9), a textbook small-sample, optimistic-estimate problem.
- The strongest predictor across these studies is **previous injury** (RR 3.8). Any system should include injury history before giving weight to movement features.
- A video system's honest claim is "movement-quality / load flags that may be worth a practitioner's look," not "ACL risk prediction." Screening tasks are also not match play. Movements captured in-game may differ, but there is no validation evidence that in-game video kinematics predict injury.

### Gaps
- I did not retrieve the full text of the Hewett–Krosshaug correspondence or rebuttals. A formal published exchange could not be confirmed.
- No prospective study validating in-game, broadcast or phone-video pose features against injury outcomes was found within this search budget.

## 2. The acute:chronic workload ratio (ACWR) controversy and mathematical coupling

### Takeaway
ACWR, once IOC-endorsed for load-based injury-risk monitoring, is now heavily disputed. The critiques: mathematical coupling (the acute week is inside the chronic window), ratio artefacts, an initial-value problem with EWMA, confounding, and a lack of causal justification. A system should not build "risk" on ACWR thresholds (such as a 0.8–1.3 "sweet spot") as if they were validated.

### Cited Findings
- **Lolli et al. (2019, BJSM 53(15):921)**: the conventional ACWR is mathematically coupled. The most recent week appears in both the acute and chronic loads, which produced a spurious correlation of r = 0.52 in simulated data on 1,000 athletes. In their worked example the coupled ratio was 1.45 and the uncoupled ratio 1.71. They recommend uncoupled ACWRs at minimum. — [BJSM 53/15/921](https://bjsm.bmj.com/content/53/15/921.full)
- A 2020 IJSPP case study (elite basketball and weightlifting) found low practical risk that coupling causes spurious correlations in that dataset. The literature is not unanimous. — [ECU repository](https://ro.ecu.edu.au/ecuworkspost2013/7321/)
- **Impellizzeri et al. (2020, IJSPP 15(6):907–913)**, "ACWR: Conceptual Issues and Fundamental Pitfalls": recommending that athletes manipulate a prognostic factor assumes a causal effect. The statistical properties of ratios make ACWR inaccurate, add noise and create artefacts. — [Scinapse record](https://scinapse.io/papers/3033238671); [UTS OPUS](https://opus.lib.uts.edu.au/handle/10453/141898)
- **Impellizzeri et al. (2021, Sports Medicine)**, "What role do chronic workloads play in the ACWR? Time to dismiss ACWR and its underlying theory": substituting contrived chronic loads gives similar associations, which they argue disproves the aetiological theory behind the ratio. — [Univr PDF](https://iris.univr.it/retrieve/e34cfb98-e922-4c2f-aab5-18583ab7e31b/Impellizzeri_What%20Role%20Do%20Chronic%20Workloads%20Play_SportMed_2021.pdf)
- **Wang, Trejo Vargas, Stokes, Steele & Shrier (2020, Sports Medicine 50(7):1243–54)**: the IOC recommended ACWR with thresholds. A ratio may not be an appropriate way to represent change in activity. EWMA-based ACWR has an initial-load problem and does not suit sports with tapering. The paper proposes causal-inference-based alternatives and flags unmeasured confounding and misuse for subsequent injuries. — [Springer](https://link.springer.com/article/10.1007%2Fs40279-020-01280-1); [arXiv preprint](https://web3.arxiv.org/pdf/1907.05326)
- A 2021 Frontiers editorial calls the ACWR literature "controversial", with evidence both for and against. — [PMC8138569](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8138569/)

### Inferences
- If a system shows workload context, it should model acute and chronic load as separate covariates, or use distributed-lag or time-varying exposure models within a time-to-event framework (see section 5). It should not apply a ratio threshold. Any "spike" flag should be labelled descriptive ("load is X% above your 4-week norm"), not a risk estimate.

### Gaps
- No consensus replacement metric has been established. Choosing among alternatives (separate covariates, EWMA, DLNM) remains an empirical question.

## 3. Realistic accuracy of ML injury prediction, and common pitfalls

### Takeaway
Reviews report AUCs from about 0.52 to 0.99, with a typical median near 0.75–0.80. Almost all of these models are at high or unclear risk of bias, internally validated at best, rarely calibrated and never externally validated, so high AUCs are probably optimistic. A realistic expectation for honest, externally validated performance is modest discrimination (roughly 0.6–0.7). This is my inference and not a pooled estimate.

### Cited Findings
- **Van Eetvelde et al. (2021, J Exp Orthop)**: an ML injury-prediction review using the Newcastle–Ottawa Scale. Performance ranged from poor (accuracy 52%, AUC 0.52) to strong (AUC 0.87, F1 85%). — [PMC8046881](https://pmc.ncbi.nlm.nih.gov/articles/PMC8046881); [Springer](https://link.springer.com/article/10.1186/s40634-021-00346-x)
- **Bullock et al. (2022, Sports Medicine; DOI 10.1007/s40279-022-01698-9)**, "Just how confident can we be in predicting sports injuries?": 30 studies and 204 models. **No study externally validated a model.** 98% of models (93% of studies) were at high or unclear risk of bias. 10% did an a priori sample-size calculation and 47% did internal validation. 63% reported discrimination but only 7% reported calibration. 13% gave model equations. No ML study reported code or hyperparameters. "No models could be recommended for use in practice." — [Keele repository](https://keele-repository.worktribe.com/output/423719/just-how-confident-can-we-be-in-predicting-sports-injuries-a-systematic-review-of-the-methodological-conduct-and-performance-of-existing-musculoskeletal-injury-prediction-models-in-sport)
- **Leckey et al. (2025, BJSM, scoping review)**: logistic regression outperformed ML in 4 of 12 head-to-head studies. Three studies reported AUC above 0.9, but their clinical relevance is questionable. — [via search summary, repository.up.ac.za](https://repository.up.ac.za/bitstreams/b8f6cb2e-829b-4418-a8f9-f01c5a3901ce/download)
- **Yuan et al. (2026, J Sports Sci Med)**: a PROBAST-assessed review of non-contact lower-limb injury prediction (15 of 92 studies). The best AUC was 0.91. It warns that relying on AUC alone hides poor minority-class recognition in imbalanced data. — [JSSM full text](https://www.jssm.org/jssm-25-172.xml-Fulltext)
- **Frontiers in Public Health review (dated Nov 2026; verify)**: 15 studies, median study-level AUC 0.80 (IQR 0.75–0.83, range 0.63–0.99). 8 studies were at high risk of bias. Performance metrics alone are judged insufficient. — [Frontiers](https://www.frontiersin.org/articles/1938641)
- **TRIPOD+AI (Collins et al., 2024, BMJ 385:e078378)**: a 27-item checklist plus an abstracts checklist harmonising reporting for regression and ML prediction models. It supersedes TRIPOD 2015. — [PMC11025451](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11025451/)

### Inferences
Pitfalls to design against, drawn from the above:
- **Class imbalance.** Injuries are rare per athlete-exposure. Report PR-AUC, sensitivity and PPV at the operating threshold, and calibration, not only ROC-AUC or accuracy. Avoid naive oversampling (SMOTE) before splitting, because it inflates metrics and distorts calibration.
- **Data leakage.** Split by athlete and by time, with forward-chaining validation. Never let the same athlete's sessions, or post-injury data, appear in both training and test sets. Feature engineering, including normalisation and selection, must sit inside the cross-validation folds.
- **Small samples and events.** The few dozen events seen in the ACL cohorts support only a handful of parameters. Use penalised or regularised models with few, prespecified, evidence-based features.
- **External validation.** Validate on a different team, season, sport or camera setup before any claim.
- **Reporting.** Follow TRIPOD+AI, assess with PROBAST (and PROBAST+AI where applicable), and publish model and code.
- **Logistic-regression baseline.** Compare against it, since it often matches ML.

### Gaps
- I did not retrieve Bullock 2022's exact risk-of-bias tool from the full text (it is presumably PROBAST) or pooled AUCs from it.
- No sport-specific external-validation AUC benchmark exists, because essentially no models have been externally validated.

## 4. Calibrating and communicating risk: calibration, uncertainty, pose-error propagation, within-athlete baselines, hybrid rules plus ML

### Takeaway
Discrimination is not enough. Report calibration (intercept, slope, curves) and the Brier score, and give uncertainty intervals. Propagate pose-estimation error, which is several degrees and worse in the frontal plane and at oblique camera angles, through to joint angles and any flag. Detect change against each athlete's own baseline using MDC/SWC, control charts or Bayesian n-of-1 models.

### Cited Findings
- **Van Calster et al. (2019, BMC Medicine 17:230)**, "Calibration: the Achilles heel of predictive analytics" (STRATOS): calibration gets too little attention. A model can discriminate well yet give unreliable absolute risks. Flexible ML models can be badly miscalibrated. Calibration suffers from case-mix differences and overfitting. The paper defines a hierarchy of mean calibration (calibration-in-the-large), weak calibration (intercept 0, slope 1) and calibration curves. Calibration curves at validation need large samples, and models should be updated or recalibrated when indicated. — [PubMed 31842878](https://pubmed.ncbi.nlm.nih.gov/31842878/); [PMC6912996](https://pmc.ncbi.nlm.nih.gov/articles/PMC6912996)
- Only 7% of sports injury prediction studies reported calibration (Bullock 2022). — [Keele repository](https://keele-repository.worktribe.com/output/423719/just-how-confident-can-we-be-in-predicting-sports-injuries-a-systematic-review-of-the-methodological-conduct-and-performance-of-existing-musculoskeletal-injury-prediction-models-in-sport)
- **Pose-estimation measurement error**:
  - A 2021 review found markerless temporospatial measures broadly equivalent to marker-based ones, but "joint angles are not yet sufficiently accurate for clinical applications." — [PMC8492027](https://pmc.ncbi.nlm.nih.gov/articles/PMC8492027)
  - Without a gold standard such as biplanar videoradiography, the true accuracy of markerless systems is unknown. — [PeerJ 2022, Wade et al.](https://peerj.com/articles/12995)
  - OpenPose accuracy depends significantly on camera viewing angle and distance (Baldinger 2025). — [PMC11819822](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11819822/)
  - In one treadmill study, a 45° anterolateral camera gave hip and knee flexion/extension MAE of about 2.35°–3.06°. Single-camera validation focuses on sagittal flexion/extension in healthy cohorts. — [JMIR 2026 review](https://www.jmir.org/2026/1/e91609/PDF)
  - MediaPipe and YOLOv8-Pose can approach marker-based accuracy only under some conditions, and accuracy depends heavily on task, camera setup and processing pipeline. — [Frontiers Sports Act Living 2025](https://www.frontiersin.org/journals/sports-and-active-living/articles/10.3389/fspor.2025.1712332/full)
- **Within-athlete baselines**:
  - Reviews favour single-athlete designs, trend analysis and statistical process control (control charts). — [escholarship PDF](https://escholarship.org/content/qt37q6286r/qt37q6286r.pdf?t=qadyoo); [MDPI Sports 2019](https://www.mdpi.com/2075-4663/7/5/105)
  - A 2026 Sports Medicine paper recommends athlete-specific baselines with SD-based thresholds and minimum detectable change (MDC), separating real change from day-to-day noise and measurement error. — [Springer s40279-026-02417-4](https://link.springer.com/article/10.1007/s40279-026-02417-4)
  - Harry et al. (JSCR) recommend combining smallest worthwhile change (SWC), CV and SEM rather than arbitrary 5–10% thresholds. — [MDX repository](https://repository.mdx.ac.uk/download/00cc907ddcdaad5b0d3240d70573c8fb46f0a6f00fbb6cc4da431e52ab8b26b3/496683/Individual%20Stats%20Paper%20%28JSCR%20accepted%29.pdf)
  - Bayesian n-of-1 methods give probabilistic statements about true change across serial tests (2025 preprint, not peer-reviewed). — [medRxiv](https://www.medrxiv.org/content/10.1101/2025.09.22.25336149.full.pdf)
- Bittencourt's "risk pattern recognition" framing supports combining multiple determinants (history, load, movement) rather than a single test. — [BJSM 2016](https://bjsm.bmj.com/content/early/2016/07/21/bjsports-2015-095850.abstract)

### Inferences
Concrete recommendations for a video flagging system, synthesised from the above:
1. **Measurement first.**
   - Quantify per-joint, per-plane and per-camera-angle error (bias and SD) against a marker-based reference for each supported movement.
   - Propagate that error by Monte Carlo over the keypoints, or use per-keypoint confidence and multi-frame or multi-view fusion, to get an interval on each angle.
   - Suppress flags when the interval spans the threshold, or when the camera view is oblique for a frontal-plane metric.
   - A 3° error is comparable to the 4.6° valgus threshold reported by Hewett's group, so frontal-plane flags from monocular video are especially fragile.
2. **Within-athlete change detection.**
   - Establish a baseline over several sessions and compute the athlete's MDC from test–retest SEM, which includes pose error.
   - Flag only changes above the MDC, using control charts (EWMA or CUSUM) or a hierarchical Bayesian model. The model shrinks individual estimates toward the population when data are sparse and reports a posterior probability of true change.
3. **Hybrid rules plus learned models.**
   - Use transparent, evidence-graded rules (prior injury, return-to-play phase, large deviation from baseline) as the backbone.
   - Treat learned models as secondary and adjust them only where externally validated. Rules are auditable and degrade gracefully when ML data are scarce.
4. **Calibration.**
   - Recalibrate with Platt or isotonic scaling, or logistic recalibration of the intercept and slope, on a held-out time-forward set.
   - Report calibration curves, intercept and slope, Brier score (and scaled Brier), and decision-curve or net-benefit analysis.
   - Recalibrate per sport and level, since case-mix shifts break calibration.
5. **Uncertainty.**
   - Show intervals (bootstrap, Bayesian posterior or conformal) rather than point risks.
   - Conformal prediction gives distribution-free coverage under exchangeability, but athlete time series violate exchangeability. Use group- or time-aware variants and state that limitation.
6. **Communication.**
   - Present flags as tiered ("worth a look", "notable change from your baseline") with the reason and the measurement confidence.
   - Avoid percent injury probabilities unless calibrated and validated externally.

### Gaps
- No peer-reviewed application of conformal prediction to sports injury prediction was found within this search budget. Its recommendation here rests on general ML principles, not sport evidence.
- I found no published study that formally propagates pose-estimation error through to injury-risk outputs. This appears to be an open research gap.
- I did not retrieve numeric frontal-plane (valgus) error for monocular pose models. Frontal-plane error is generally reported to be worse than sagittal, but this search did not quantify it.

## 5. Time-to-event and recurrent-event modelling

### Takeaway
Injury data are time-varying exposures with repeated, competing outcomes. Cox or frailty models with time-varying covariates, competing risks and shared frailty for subsequent injuries suit the problem better than a cross-sectional "injured yes/no" classifier.

### Cited Findings
- **Nielsen et al. (2019, BJSM 53(1):70–78)**, "Time-to-event analysis for sports injury research part 2: time-varying outcomes", and its companion part 1 on time-varying exposures:
  - Time-to-event methods handle time-varying outcomes, competing risks and multiple subsequent injuries.
  - Use shared frailty for subsequent injuries, which corrects for less injury-prone athletes being selected over time.
  - Use a competing-risks setup for multiple injury types.
  - Plan for at least about 5 injuries per exposure state or transition.
  - Only 8 of 66 (12%) BJSM 2017 original articles used time-to-event statistics.
  — [PMC6317441](https://pmc.ncbi.nlm.nih.gov/articles/PMC6317441); [Part 1 PDF](https://runsafe.au.dk/fileadmin/user_upload/Nielsen_BJSM_2018_time-to-event_exposures.pdf); [Part 2 PDF](https://runsafe.au.dk/fileadmin/user_upload/Nielsen_BJSM_2018_time-to-event_outcome.pdf)
- Wang et al. (2020) recommend causal-inference-based strategies for activity–injury analysis. — [Springer](https://link.springer.com/article/10.1007%2Fs40279-020-01280-1)

### Inferences
- Model exposure time (minutes or sessions), with movement-quality and load features as time-varying covariates and an athlete frailty term. This gives hazard-based outputs that can be calibrated over a fixed horizon (for example "next 4 weeks") and handles repeat injuries properly.

### Gaps
- No search on discrete-time ML survival methods (such as DeepHit, or random survival forests) applied to sport was performed.

## 6. Framing, regulation (FDA, EU MDR) and ethics/privacy of athlete biometric data

### Takeaway
Present the product as general-wellness "movement-quality / training-load flags", not disease or injury diagnosis or prevention claims. This is key to staying under the FDA's general-wellness policy (revised Jan 2026) and outside EU MDR medical-device scope. Pose and biometric data is likely GDPR special-category data, and league CBAs restrict how wearable and biometric data may be used.

### Cited Findings
- **FDA General Wellness guidance, revised Jan 6, 2026** (supersedes 2019):
  - The two-part test is unchanged: intended for general wellness only, and low risk.
  - Enforcement discretion now explicitly covers non-invasive "wearables" monitoring physiological parameters.
  - Products must avoid claims or contexts suggesting diagnosis, cure, mitigation, prevention or treatment of disease.
  - It followed a 2025 FDA warning letter to WHOOP.
  — [Covington](https://www.cov.com/news-and-insights/insights/2026/01/fda-issues-revised-guidance-on-general-wellness-products); [Cooley](https://www.cooley.com/news/insight/2026/2026-01-20-fda-opens-aperture-for-wearables-in-latest-general-wellness-guidance); [Foley](https://www.foley.com/insights/publications/2026/01/digital-health-policy-fda-relaxes-restrictions-over-wearables-and-ai-decision-ma/)
  - These are law-firm summaries; verify against the FDA text.
- Marketing claims remain the key determinant of regulatory status. — [Bloomberg Government](https://news.bgov.com/safety/fda-eases-wellness-device-regulation-but-marketing-is-still-key)
- **EU MDR Rule 11** (Annex VIII) classifies standalone software by intended purpose. MDCG 2019-11 is the (non-binding) guidance. The Commission proposed revising Rule 11 in December 2025 to lower software risk classes, though key terms are still contested. — [Johner Institute](https://blog.johner-institute.com/regulatory-affairs/mdr-rule-11/); [Osborne Clarke](https://www.osborneclarke.com/insights/revised-eu-medtech-regulations-proposal-sharpens-software-and-cybersecurity-rules-digital); [EU MDCG 2019-11](https://ec.europa.eu/docsroom/documents/37581/attachments/1/translations/en/renditions/native)
- Whether software is a medical device in EU law turns on the manufacturer's stated intended purpose. — [Cambridge, Eur J Risk Regulation](https://www.cambridge.org/core/product/A3E93F49605216B284554F3FBF1664AE)
- **GDPR Article 9**: health data is special-category data requiring a lawful basis plus an Article 9 condition, typically explicit consent, along with transparency, data minimisation and retention limits. — [PMC7381013](https://pmc.ncbi.nlm.nih.gov/articles/PMC7381013)
- **League CBAs**:
  - **NFL 2020 CBA**: allows biometric collection, restricts its use in contract negotiations, and requires notice to the NFLPA for sensor data used commercially. — [OverTheCap Art. 51 §14](https://overthecap.com/collective-bargaining-agreement/article/51/section/14)
  - **NBA 2017 CBA**: wearables are voluntary, and data cannot be used in contract negotiations. — [Vice](https://creators.vice.com/en/article/8qy5eg/the-new-nba-cba-addresses-wearable-technology-but-what-does-that-mean)
  - **MLB 2017 CBA**: wearables are voluntary with no consequences for declining, with no commercial use and no use in salary arbitration. — [SportsBusiness Daily](https://www.sportsbusinessdaily.com/Daily/Issues/2017/07/28/Technology/baseball-bargaining-agreement-wearable.aspx)
  - Across leagues, the common elements are consent, confidentiality, limits on commercial use, deletion rights and bans on use in contract talks. — [Duke Law & Tech](https://deeptech.duke.edu/blog-post/no-pain-no-privacy-athletic-wearables-and-limits-consent/)
  - The consent-validity concern is the employer power imbalance. — [Duke](https://deeptech.duke.edu/blog-post/no-pain-no-privacy-athletic-wearables-and-limits-consent/)

### Inferences
- Copy and UI should avoid "predicts/prevents injury" language. Use "movement-quality changes" and "flags for review by a qualified practitioner." This is both more honest, given sections 1 and 3, and regulatorily safer.
- **Data design**: process video on-device or minimise retention, store derived keypoints rather than raw video where possible, and get explicit consent. Give athletes access and deletion rights, and bar use of the data in selection or contract decisions, mirroring CBA norms.
- **Ethics**: false-positive flags can cause benching or anxiety, and false negatives give false reassurance. Calibrated, uncertainty-aware, practitioner-in-the-loop flags mitigate both.

### Gaps
- I did not confirm from primary text whether pose keypoints alone count as "biometric data" (GDPR Art. 4(14) / Art. 9) or as health data. This likely depends on the purpose (identification versus health inference) and needs legal review.
- Exact 2023 NBA CBA wearable provisions were not checked. The cited NBA rules are from the 2017 CBA.
