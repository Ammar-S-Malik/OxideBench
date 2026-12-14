# Similar Projects: Sports Biomechanics Tracking and Injury-Risk Prediction (Video and Wearables)

Research date: 2026-12-13. About 25 web searches. Most findings come from search snippets and abstracts, not full-text reads. Older items are flagged with their year. "Validated" here means peer-reviewed or regulator-reviewed evidence. "Marketing" means a claim made only by the vendor, its investors or the press.

## Commercial products: what each claims, what it senses, and what has been validated

### Takeaway
The commercial field splits into three groups. The first measures movement (markerless mocap, GPS/LPS wearables, stadium optical tracking), and its accuracy has a moderate-to-good peer-reviewed base, though much of it is vendor-co-authored. The second predicts injury (Zone7, Sparta's MSK score, NFL Digital Athlete), and it has almost no independent peer-reviewed proof of prediction. In at least one case (Sparta) an independent audit found the risk score behaves paradoxically. No commercial product found does video-first injury-risk work across many sports including surfing.

### Cited Findings

**Markerless motion capture (lab/field, multi-camera or phone)**
- Theia3D (Theia Markerless, Kingston, Ontario): the core validation papers (Kanko et al. 2020/2021) found gait kinematics comparable to marker-based capture in sagittal, frontal and transverse planes. The 2020 preprint discloses that a co-author is President of Theia Markerless, which is a conflict of interest — [bioRxiv preprint](https://www.biorxiv.org/content/10.1101/2020.12.10.420075v1.full.pdf); [Frontiers review citing Kanko 2021a](https://www.frontiersin.org/articles/10.3389/fnhum.2022.867474/full)
- Theia3D independent work: a between-day study by independent researchers found Theia3D gait analysis reliable. Other groups have tested it in Parkinson's patients (valid for spatiotemporal variables, with gait speed and step length as exceptions), in children (a 2024-25 LJMU paper says it "has yet to be clinically validated" for kids) and with tight vs loose clothing (Augustine et al., PeerJ 2025). There is also a Varcin & Boocock systematic review of Theia3D accuracy and reliability — [PMC11700486](https://pmc.ncbi.nlm.nih.gov/articles/PMC11700486); [PeerJ 18613](https://peerj.com/articles/18613); [LJMU paper](https://researchonline.ljmu.ac.uk/id/eprint/27367/1/Comparison%20of%20Theia3D%20and%20the%20conventional%20gait%20model%20in%20typically%20developing%20children%20and%20adults%20in%20a%20clinical%20gait%20laboratory.pdf)
- Uplift Labs: offers mobile 3D motion capture using "a pair of iPhones or iPads and a couple of tripods". In 2023 its CEO said "over a third" of MLB teams had used it — [TechCrunch, Jun 2023 (older)](https://techcrunch.com/2023/06/29/major-league-baseball-embraces-3d-motion-tracking-to-scout-players)
- Uplift Labs validation: a preregistered (OSF) concurrent-validity and test-retest study compared 2 iPhones running Uplift software with a 12-camera Qualisys system on countermovement jumps, one week apart, using Bland-Altman LOA and ICC. It was published in Sensors in 2026 (vol. 26). I could not retrieve the agreement values — [MDPI Sensors 26(12):3934](https://www.mdpi.com/1424-8220/26/12/3934)
- Uplift pricing: the Uplift Capture team app is free to download but only works for organizations on the Uplift platform, and enterprise pricing is not public. A consumer app (launched 2024 for gym-goers) has a Pro tier at $5.99/month or $59.90/year — [App Store listing](https://apps.apple.com/us/app/id1501907981); [Fast Company](https://www.fastcompany.com/91195629/uplift-labs-launches-app-for-everyday-gymgoers); [App Store consumer app](https://apps.apple.com/app/apple-store/id1507252361)
- DARI Motion (Scientific Analytics): received FDA 510(k) K180880 on Mar 7, 2019, billed as the "first markerless motion analytic system" cleared. It uses off-the-shelf cameras. The clearance indication covers quantifying and displaying movement for rehab and PT assessment and training, not injury prediction. The 510(k) reports no statistically significant joint-angle differences vs a Vicon/Peak Motus predicate and no significant force differences vs force plates. The summary does not describe how training-set ground truth was built — [Innolitics 510(k) K180880](https://510k.innolitics.com/device/K180880); [HSS news](https://news.hss.edu/fda-clears-first-markerless-motion-analytic-system/)
- DARI independent research is mostly reliability work (repeatability of 5 algorithm-derived "motion health" scores across 6 sessions, and dual 8-camera 240 Hz setups) — [PMC10929051](https://pmc.ncbi.nlm.nih.gov/articles/PMC10929051); [PMC9506483](https://pmc.ncbi.nlm.nih.gov/articles/PMC9506483)
- Physimax: appears in a 2022 article only as one of the companies touting single-smartphone solutions. I found no FDA filing or validation study — [MDPI JFMK 7(3):65](https://www.mdpi.com/2411-5142/7/3/65)

**Force plates and "MSK health" scores**
- Sparta Science: a 2024 algorithmic audit in MSSE found its proprietary injury-risk output linked higher jump height to higher risk and higher body weight to lower risk. It also found that MSK Health scores "paradoxically improved with lower effort", and the authors warn about "undisclosed and unvetted algorithms" — [preprint/review summarizing the audit](https://www.preprints.org/manuscript/202512.1831); [x-mol listing](https://x-mol.com/paper/1879926189976911872)
- Studies cited in Sparta's favour (Pontillo 2021 ACL, Mayberry 2020 elbow) used generic countermovement-jump variables (Load/Explode/Drive), not the MSK injury algorithm itself — [Frontiers in Physiology 2023](https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2023.1088813/epub)
- An Australian Army reliability study found Sparta variable ICCs from 0.28 to 0.91, i.e. poor to excellent — [JCU repository](https://researchonline.jcu.edu.au/77271/1/77271.pdf)

**Wearables (GPS/GNSS, LPS, IMU)**
- Catapult (Vector S7) and STATSports (Apex Pro) both showed "suitable validity" for speed and acceleration against a laser criterion. The older Catapult S5 OptimEye showed poor sprint reliability (distance ICC 0.131, peak speed ICC 0.323) — [ACU Duthie 2023](https://acuresearchbank.acu.edu.au/download/c8627588e0f20a60463017eddf12fc4919f2b3f685980f748e26ff6edee30395/1296049/OA_Duthie_2023_The_validity_of_raw_custom_processed.pdf); [SciELO Motriz](https://www.scielo.br/j/motriz/a/tjRy8rKtmqNJknPq7q4z9cb/abstract/?lang=en)
- STATSports Apex Pro inter-unit reliability: the authors advise against swapping units between athletes or sessions — [St Mary's repository](https://research.stmarys.ac.uk/id/eprint/6939/2/Interunit%20reliability%20of%20STATSports%20APEX%20global%20navigation%20satellite%20system%20and%20accelerometer%20derived%20metrics%20during%20shuttle%20run%20protocols%20of%20varied%20d%20%281%29.pdf)
- Kinexon LPS: validated in handball and football against a camera reference, with good-to-moderate validity, better outdoors, and more outlier errors than GPS. A separate study found 20 Hz LPS beat 10/18 Hz GPS for validity and reliability — [PMC TUM/Sensors](https://mediatum.ub.tum.de/doc/1726468/document.pdf); [PMC5805339](https://pmc.ncbi.nlm.nih.gov/articles/PMC5805339)
- A scoping review found validation methods so heterogeneous that wearable validity could not be pooled, and found that the newest commonly used GNSS devices had not been peer-reviewed at the time (2020, older) — [PubMed 33062300](https://pubmed.ncbi.nlm.nih.gov/33062300/)

**Stadium optical and broadcast tracking**
- MLB Statcast / Hawk-Eye: in all 30 parks since 2020, with 12 cameras (5 pitch, 7 player). Pose tracking covers 18 skeletal points at 30 Hz, and MLB lists "better biomechanical tracking" as a feature — [Built In](https://builtin.com/articles/mlb-statcast-tech-update-hawk-eye-integration); [MLB.com 2020](https://www.mlb.com/news/2020-statcast-update-includes-pose-tracking-capabilities)
- A 2026 arXiv paper says joint-level baseball biomechanics are "derived almost exclusively" from Hawk-Eye-type multi-camera systems, and it validates pose-derived biomechanics against that tracking — [arXiv 2603.04864](https://arxiv.org/html/2603.04864v1)
- NBA / Hawk-Eye: a multi-year deal from 2023-24 tracks 29 body points per player plus the ball in 3D. Sources disagree on camera count (12 per the March 2023 announcement, 14 per The Guardian, Oct 2023). It replaced Second Spectrum's single-point-per-player tracking, and Second Spectrum kept its League Pass role. Sportradar is the exclusive data distributor — [Sports Video Group](https://www.sportsvideo.org/2023/03/09/nba-taps-sonys-hawk-eye-for-data-tracking-beginning-with-2023-24-season); [ESPN](https://www.espn.com/nba/story/_/id/35818363/nba-use-hawk-eye-tracking-system-follow-players-ball); [NBA PR](https://pr.nba.com/nba-sony-hawk-eye-innovations-partnership)
- "SkeleTRACK": no search result confirmed this product name. It may be internal Hawk-Eye branding. Treat it as unverified.
- SkillCorner (broadcast-video tracking, soccer): its self-run test used 10 camera positions at Sunderland's stadium against EPL official tracking. It reports player ID of about 90-98%, ball tracking above 92% and PSV-99 "closely aligned". This is self-reported, with no full error tables — [SkillCorner article](https://www.skillcorner.com/articles/does-camera-position-and-capture-style-affect-tracking-quality)
- An independent FIFA-invited study of three unnamed commercial broadcast-CV providers found total-distance bias ranging from -21.8% to +24.3%. That is wide vendor variance — [Sheffield Hallam, Mills](https://shura.shu.ac.uk/37394/1/Mills-ConcurrentValidityOf%28VoR%29.pdf)

**Injury-risk prediction platforms**
- Zone7 (soccer, workload-based AI): its validation was run with 11 pro teams on clubs the model had not seen. It flagged elevated risk in the 7 days before 306 of 423 injuries, which it called "72% accuracy". That figure is really sensitivity; false-positive rate and AUC were not reported in the source. Injury-type prediction was not statistically significant. The source is an HBS student write-up of company data, not peer review — [HBS Digital Initiative](https://d3.harvard.edu/platform-digit/submission/zone7-future-of-ai-in-football-soccer/)
- An older (2019) Samford blog cites "95% accuracy" and "80% reduction in days lost" for Zone7. These are unverifiable and conflict with the 72% figure, so treat them as marketing — [Samford 2019](https://www.samford.edu/sports-analytics/fans/2019/Is-Artificial-Intelligence-Really-Preventing-Injuries)
- Zone7 corporate status: $2.5M seed (2019) and a Series A in July 2021 led by Blumberg (totals reported at $10.7M or $21M, so sources conflict). It merged into or was acquired by Svexa in April 2024 and now operates under the Svexa brand, with undisclosed terms — [TechCrunch 2019](https://techcrunch.com/2019/02/26/zone-7-raises-2-5-million-seed-round-to-predict-injury-risk-for-athletes); [Blumberg Capital](https://blumbergcapital.com/news-insights/svexa-and-zone7-merge-to-offer-ai-suite-of-performance-tools/); [PitchBook](https://pitchbook.com/profiles/company/232532-56)
- NFL Digital Athlete (AWS): the partnership was announced in Dec 2019. All 32 clubs have a portal with daily training volume, injury risk and league benchmarks, and 2025 was the third season with full access. It was used to simulate 10,000 seasons for the Dynamic Kickoff rule and to model the hip-drop tackle ban. The NFL credits data-driven equipment work in part for the lowest concussion count on record in 2024. A team official told AP that a causal link to fewer injuries "can't be confirmed". There is no peer-reviewed validation of the risk model — [NFL.com](https://www.nfl.com/playerhealthandsafety/equipment-and-innovation/aws-partnership/advancing-player-health-and-safety-with-the-digital-athlete); [AP via Fox Sports, Oct 2025](https://www.foxsports.com/articles/nfl/nfl-uses-ai-to-predict-injuries-aiming-to-keep-players-healthier)

**Surf-specific**
- Rip Curl SearchGPS 2 (launched Sept 2018, older): a wrist GPS that counts waves, speed and distance, with Surfline swell/wind data. It is 25% smaller than v1. It is still listed by some retailers but out of stock at others, and one Rip Curl page says it is not compatible with Windows 11 or Android. It measures position only, with no biomechanics or injury features — [Rip Curl blog](https://www.ripcurl.com/us/blog/introducing-the-all-new-searchgps-2.html); [Rip Curl CH](https://www.ripcurl.com/ch/search-gps-2-watch.html)
- Smart surfboard and traction-pad sensing exists only as patents, research and DIY projects:
  - A USPTO patent (10625830) covers a measurement device built into a traction pad, arguing that board-mounted or worn sensors are impractical — [USPTO 10625830](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10625830)
  - Pukas and Tecnalia "SurfSens" had pressure, flex, compass and accelerometer sensors, added about 1.4 lb and streamed to ROS — [Complex](https://www.complex.com/pop-culture/a/damien-scott/new-high-tech-surfboard-helps-improve-surf-skills)
  - Research used a capacitive tactile array with up to 8,192 elements for foot pressure — [Eureka Magazine](https://eurekamagazine.co.uk/content/technology/surfers-under-pressure)
  - In a DIY piezo pad, the builder said it "lasted two sessions" because of salt water — [Instructables iSurfboard](https://www.instructables.com/ISurfboard); [Hackaday DARK-labs](https://hackaday.io/project/166977-data-generated-surfboards)
- Surfline has a public Roboflow "surfer-spotting" detection model, which suggests in-house CV for surf cams. There are also several community surf and surfboard-keypoint datasets on Roboflow Universe — [Roboflow Surfline model](https://universe.roboflow.com/surfline/surfer-spotting/model/2); [surfboard keypoint](https://universe.roboflow.com/fians-space/surfboard-keypoint-sismw); [surfers project by James Moore](https://universe.roboflow.com/james-moore-gkzhh/surfers-i3q04)

### Inferences
- The validated layer is measurement (joint angles, speed, distance). The prediction layer (risk scores) is mostly marketing or internal league tools. A new project would be credible if it separated the two clearly and published measurement validation first.
- Zone7's "72%" is sensitivity without specificity. Any comparable claim from a new system should report AUC, calibration, precision at fixed alert rates, and the number of alerts per injury.
- League-wide pose tracking (MLB 18 points, NBA 29 points, NFL Next Gen Stats + Digital Athlete) is locked behind league data rights. A video-first system for amateur, college, youth or non-league sports (surf, club soccer, HS football) faces less competition from these.
- Hardware-in-water surf sensing keeps failing on durability. That supports a video-first approach (drone or shore camera) for surfing.

### Gaps
- I did not retrieve vendor-specific data for Kinexon (beyond LPS validity), Catapult/STATSports pricing, Second Spectrum/Genius Sports, Sportlogiq, Kitman Labs, Hudl, Kinetisense, or Trace (the surf/action-sports tracker, which I believe is defunct but could not confirm). The report writer should treat these as unresearched rather than assume.
- I found no source confirming "SkeleTRACK" as a Hawk-Eye product name.
- The numeric agreement results of the 2026 Uplift Sensors paper were not retrieved.
- I found no peer-reviewed external validation of the Zone7 or NFL Digital Athlete injury models.
- I found no public pricing for any enterprise tool (Theia, Kinexon, Catapult, Zone7, Kitman, Hawk-Eye).

## Open-source and academic systems and datasets

### Takeaway
Open-source markerless pipelines (OpenCap, Pose2Sim with OpenSim, Sports2D) have peer-reviewed accuracy of roughly 3-10 degrees RMSE on gait, running, cycling and functional tasks. They degrade on movements outside their training data. Off-the-shelf pose models also perform poorly on fast athletic motion until fine-tuned on sports data (AthletePose3D). This is the key technical risk for surfing and contact sports.

### Cited Findings
- OpenCap (Stanford, Uhlrich et al., PLOS Comp Bio 2023) estimates 3D kinematics and kinetics from 2+ smartphone videos using pose estimation, a deep-learning marker enhancer and OpenSim models — [PMC10586693](https://pmc.ncbi.nlm.nih.gov/articles/PMC10586693)
- OpenCap's kinematic RMSE is about 2.0-10.2 degrees according to a secondary citation, comparable to IMU or 8-camera video. Independent tests are mixed: it is accurate for spatiotemporal parameters but weaker on kinematics in the Timed Up and Go test, especially when walking away from the cameras. Frontal hip RMSE was under 6 degrees in functional tasks — [MDPI Sensors 2024](https://www.mdpi.com/1424-8220/24/10/3091); [NSF PAR](https://par.nsf.gov/biblio/10587710)
- OpenCap's original marker enhancer failed on out-of-distribution movements, with mean error 40.4 degrees and max 252 degrees. A retrained enhancer (Falisse et al.) cut this to 4.1 degrees — [PMC11275905](https://pmc.ncbi.nlm.nih.gov/articles/PMC11275905)
- OpenCap Monocular (single camera) was validated against marker mocap and force plates in a 2026 preprint — [arXiv 2603.24733](https://arxiv.org/pdf/2603.24733)
- Pose2Sim (Pagnon et al.):
  - Robustness paper (2021): MAE of 0.35-1.6 degrees under degraded images, fewer cameras or calibration error.
  - Accuracy paper (2022): mean errors of 3.0, 4.1 and 4.0 degrees for walking, running and cycling, with sagittal CMC above 0.9. The exception was a systematic 15-degree hip offset in running (CMC 0.65), and the study had only 1 participant.
  - [Sensors 2022 Part 2](https://www.mdpi.com/1424-8220/22/7/2712); [Sensors 2021 Part 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC8512754)
- Sports2D (Pagnon & Kim, JOSS 2024) is a single-camera 2D joint and segment angle tool from video or webcam. It has no dedicated validation study, and the authors point users to Pose2Sim for 3D — [JOSS](https://www.theoj.org/joss-papers/joss.06849/10.21105.joss.06849.pdf); [GitHub](https://www.github.com/davidpagnon/Sports2D)
- AthletePose3D (Yeung et al., CVPR 2025 Workshops, CVSports) has 12 sports motion types, about 1.3M frames and about 165k postures. Pretrained SOTA monocular models did badly on athletic motion. Fine-tuning cut MPJPE from 214 mm to 65 mm (69% lower). Joint angles correlated well with ground truth, but velocities were weaker. Data and code are at github.com/calvinyeungck/AthletePose3D — [CVF open access](https://openaccess.thecvf.com/content/CVPR2025W/CVSPORTS/html/Yeung_AthletePose3D_A_Benchmark_Dataset_for_3D_Human_Pose_Estimation_and_CVPRW_2025_paper.html); [arXiv 2503.07499](https://arxiv.org/abs/2503.07499v2)
- Kaggle NFL / AWS competitions:
  - NFL 1st and Future Impact Detection (helmet impacts, 2020-21, older) — [NFL Ops](https://operations.nfl.com/updates/the-game/nfl-and-aws-ai-challenge-awards-100-000-for-new-ways-to-detect-players-helmet-impacts)
  - Health & Safety Helmet Assignment (mapping NGS player labels to helmet boxes, 2021) — [Kaggle discussion](https://kaggle.com/c/nfl-health-and-safety-helmet-assignment/discussion/285007); [GitHub example](https://github.com/AlvinAi96/kaggle-NLF-helmet-assignment)
  - Player Contact Detection (2023, 939 teams, framed by the NFL as the "next frontier of predicting injury") — [NFL.com](https://www.nfl.com/playerhealthandsafety/equipment-and-innovation/innovation-challenges/nfl-enters-next-frontier-of-predicting-injury-with-contact-detection-challenge); [Albumentations listing](https://albumentations.ai/adoption/competitions/kaggle/nfl-player-contact-detection/)
- Roboflow: many community surf datasets and models (surfer detection, surfboard keypoints), plus Surfline's own surfer-spotting model — [Roboflow Universe surf](https://universe.roboflow.com/drone-landing/surf-e7qer-egt2k); [Surfline model](https://universe.roboflow.com/surfline/surfer-spotting/model/2)
- Kellar Moore surfing-drone project (LinkedIn, Roboflow-based, "380+ keypoints"): searches returned no source mentioning this person or project. The only near match is a Roboflow "surfers" project by a "James Moore", whose listed uses include competition monitoring and rescue, but I can't confirm any link — [Roboflow surfers](https://universe.roboflow.com/james-moore-gkzhh/surfers-i3q04)

### Inferences
- "380+ keypoints" (if accurate) would almost certainly include board, wave and dense-body points rather than standard skeletal joints. COCO-style pose has 17 points, Hawk-Eye NBA 29. Treat it as an unverified LinkedIn claim.
- AthletePose3D's 214 mm to 65 mm result implies that a surf or football system needs sport-specific fine-tuning data. Surf has extra problems: occlusion by water, spray, wetsuits, and long-range drone views. No surf 3D-pose benchmark was found.
- OpenCap's out-of-distribution failure shows that pipelines validated on gait should not be assumed valid for cutting, tackling or surfing turns without task-specific validation.

### Gaps
- The Kellar Moore project could not be verified. The user should supply the LinkedIn URL.
- SportsPose and other sports 3D datasets were not separately searched.
- No Roboflow official "sports" repo (e.g. roboflow/sports) details were retrieved in this session.
- Kaggle winning-solution metrics were not retrieved.

## Academic ML injury prediction: reported AUCs and whether they held up

### Takeaway
Published ML injury models typically report AUCs of about 0.63-0.84 (review median about 0.80). Few are externally validated. Logistic regression often matches ML, and reviewers repeatedly flag overfitting from few injury events. Prospective, multi-team, external validation is the exception, and the authors who report the most honestly (Jauhiainen) call prediction very hard.

### Cited Findings
- Rossi et al. 2018 (soccer GPS workload, decision tree): mean AUC 0.76, F1 64%, sensitivity 80%, specificity 87%, as reported in a review table — [Van Eetvelde et al., J Exp Orthop 2021](https://link.springer.com/article/10.1186/s40634-021-00346-x)
- Van Eetvelde et al. 2021 systematic review: AUCs ranged from 0.52 to 0.87 across included ML injury studies — [Springer](https://link.springer.com/article/10.1186/s40634-021-00346-x)
- Ayala et al. 2019 (Int J Sports Med, 96 pro soccer players, hamstring, pre-season screening): SMOTEBoost + ADTree gave AUC 0.837, sensitivity 77.8%, specificity 83.8% — [Glos eprints](https://eprints.glos.ac.uk/6383/); [Thieme](https://thieme-connect.com/products/ejournals/abstract/10.1055/a-0826-1955)
- Follow-up by the same group in youth soccer (Robles-Palazón, Ayala et al. 2022): best AUC fell to 0.700 with F-score 0.380. A 2025 preprint warns that hamstring models above 0.80 suffer low events-per-variable and optimistic overfitting — [Robles-Palazón 2023 PDF](https://digitum.um.es/digitum/bitstream/10201/139077/1/Robles-Palaz%c3%b3n%20et%20al.%20%282023%29.pdf); [Preprints 2025](https://www.preprints.org/manuscript/202509.1699/v1/download)
- Jauhiainen et al. 2021 (Int J Sports Med, 314 youth basketball/floorball players, 3D motion analysis plus physical tests, 57 knee/ankle injuries over 3 years): cross-validated AUC 0.65 (L1 logistic regression) and 0.63 (random forest). The authors highlight "the difficulty of predicting future injuries". This is a key result for video biomechanics, since 3D movement screening gave low predictive power — [JYX](https://jyx.jyu.fi/jyx/Record/jyx_123456789_88829); [PubMed 32920800](https://pubmed.ncbi.nlm.nih.gov/32920800)
- Leckey et al. (BJSM 2025 scoping review, 38 studies): soccer was most common and AUC the most common metric. Logistic regression outperformed ML in 4 of 12 head-to-head studies. Three studies reported AUC above 0.9, but the authors call clinical relevance "questionable" — [UCC repository](https://cora.ucc.ie/bitstreams/957bbb25-2b05-4cd6-a9cd-df3732b2175e/download)
- Frontiers in Public Health systematic review (2026): across 15 studies, median AUC was 0.80 (range 0.63-0.99). The authors call for prospective external validation and calibration reporting — [Frontiers](https://www.frontiersin.org/articles/1938641)
- A 2025 PLoS One study combined Catapult GPS with player variables (34 players, Portuguese first division). It notes that most research is retrospective and correlational — [PubMed 39746031](https://pubmed.ncbi.nlm.nih.gov/39746031/)

### Inferences
- "Holding up" rate: in the examples found, results shrink when tested in new populations (Ayala 0.837 in pros vs 0.700 in youth by the same group), and the 3D-biomechanics-based model (Jauhiainen) was only 0.63-0.65. A new system should expect real-world AUC around 0.6-0.7 and frame outputs as risk-factor monitoring and load/technique flags rather than "injury prediction".
- Small samples (n of about 30-300, tens of injury events) dominate. Multi-team data pooling is the scarce asset.
- Movement-quality screening alone has weak predictive value. Combining exposure/load (from video tracking) with biomechanics may be more useful, but this is unproven.

### Gaps
- I did not find a formal meta-analysis quantifying how many ML injury models were externally replicated.
- Full-text validation designs (CV vs holdout) for Rossi and Ayala were not checked.

## Marketing vs peer-reviewed validation, and market gaps a new project could fill

### Takeaway
Peer-reviewed: Theia3D, OpenCap, Pose2Sim, Uplift (2026), DARI (FDA 510(k) plus reliability studies), and Catapult/STATSports/Kinexon positioning accuracy. Mostly marketing or internal: Zone7 accuracy, NFL Digital Athlete risk scores, SkillCorner's own accuracy study, Sparta's MSK risk score (which was contradicted by an audit), and Physimax. Clear gaps: multi-sport and surf-capable video biomechanics, transparent and externally validated risk models, and affordable tools below the pro-league tier.

### Cited Findings
- FDA clearance for DARI covers movement quantification for rehab and training, not injury prediction. No product found holds regulatory clearance for injury prediction — [Innolitics K180880](https://510k.innolitics.com/device/K180880)
- An independent audit contradicted Sparta's proprietary injury-risk algorithm — [Frontiers Physiology 2023](https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2023.1088813/epub); [Preprints 2025](https://www.preprints.org/manuscript/202512.1831)
- Broadcast CV tracking accuracy varies widely by vendor (distance bias of about ±22-24%) — [Mills, SHU](https://shura.shu.ac.uk/37394/1/Mills-ConcurrentValidityOf%28VoR%29.pdf)
- Pretrained pose models fail on fast athletic motion without sport-specific fine-tuning — [AthletePose3D](https://arxiv.org/html/2503.07499v2)
- Surf sensing hardware is limited to patents, DIY and prototypes, and seawater is a stated barrier — [Instructables](https://www.instructables.com/ISurfboard); [USPTO 10625830](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10625830)

### Inferences (gaps and lessons for a multi-sport, video-first injury-risk system)
1. **Surfing is open ground.** There are GPS watches (wave counts), Surfline cams with surfer detection, and DIY pressure pads, but no validated surf biomechanics or injury-risk product was found. Video (shore or drone) avoids the hardware durability problem.
2. **Lead with measurement validity.** Publish joint-angle and load agreement vs marker mocap or IMUs per sport and per movement (cuts, landings, tackles, pop-ups, bottom turns) before claiming risk prediction. Pre-register, as the Uplift 2026 study did.
3. **Be honest about risk metrics.** Report AUC, calibration, alerts per true injury and external-team validation. Expect AUC of about 0.6-0.75, and avoid Zone7-style "accuracy = sensitivity" framing.
4. **Make the algorithm transparent.** The Sparta audit shows black-box composite scores can reward bad effort. Use explainable features such as knee valgus, landing asymmetry and exposure counts.
5. **Sport-specific fine-tuning data is the moat.** AthletePose3D-style datasets for surfing and contact sports (occlusion, pileups, water) don't exist publicly.
6. **Target the tier below pro leagues.** Hawk-Eye, NFL Digital Athlete and Statcast are league-locked. Phone- or drone-based systems for college, high school, club and individual athletes compete mainly with Uplift, OpenCap (free) and Sports2D (free).
7. **Fuse with existing wearable data where present.** GPS/LPS validity is established, but units are not interchangeable (STATSports). Ingest it rather than rebuild it.
8. **Regulatory path.** Movement-quantification claims have a 510(k) precedent (DARI). Explicit injury-prediction claims would likely draw more regulatory scrutiny. This is an inference; FDA guidance was not checked.

### Gaps
- No market-size or pricing data for enterprise tools was collected.
- Kitman Labs, Hudl, Sportlogiq, Genius Sports/Second Spectrum and Kinetisense claims were not researched in this session and should be filled by another pass if needed.
- No news coverage from The Athletic, SBJ or Sloan was retrieved.
