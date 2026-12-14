# Estimating kinetics and speed from video: center of mass, weight distribution, GRF, joint loads, board pressure and speed

Scope note: these notes come from about 15 search and fetch calls, so coverage is limited. Numbers are only given where a source was retrieved. Some full texts could not be read (the OpenCap Monocular PDF and the Crang et al. 2025 broadcast-tracking PDF came back as compressed binary). Those gaps are flagged.

## 1. Center of mass (CoM) from pose using anthropometric tables or SMPL

### Takeaway
The standard approach is a segment-weighted CoM: 2D or 3D keypoints, then segment endpoints, then de Leva, Winter or Dempster mass fractions and CoM-location ratios. It is simple and has been used on OpenPose keypoints. I found no study that validates markerless de Leva CoM against a force-plate CoM, and even marker-based kinematic CoM models carry real error, especially once differentiated to acceleration.

### Cited Findings
- A CVPR 2021 workshop paper estimated CoM from OpenPose keypoints with de Leva segment tables to measure vertical jump height. OpenPose has no head-top landmark, so the authors used the midpoint between the ears for the head CoM, which only holds if the subject looks straight ahead. They validated against motion capture, not a force plate. — [Webering et al., CVPRW 2021](https://openaccess.thecvf.com/content/CVPR2021W/CVPM/papers/Webering_Markerless_Camera-Based_Vertical_Jump_Height_Measurement_Using_OpenPose_CVPRW_2021_paper.pdf)
- A marker-based comparison of kinematic CoM models of varying complexity found CoM-acceleration error of 14% to 36% of gravity, depending on the model. Intermediate models, which use fewer markers, can only place segment CoM along the segment's long axis (de Leva 1996; Winter 2009; Tisserand 2016). — [Peer Community Journal 2025](https://peercommunityjournal.org/articles/10.24072/pcjournal.510/)
- The usual way to validate segment inertial parameters is against force plates: compare measured GRF and CoP with the values the modeled CoM predicts. — [PLoS ONE 2017, CoP-based SIP validation](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5491329/)
- A 2025 study validated a markerless system's CoM kinematics against marker-based data using Bland–Altman analysis. I did not retrieve its numbers. — [Provot et al., BBE 2025](https://sam.ensam.eu/bitstream/10985/26366/3/IBHGC_BBE_2025_PROVOT.pdf)
- OpenCap Monocular reports a mean pelvis-translation error of 3.4 cm from a single smartphone, which is a proxy for global CoM position error. — [Gilon, Miller, Uhlrich, arXiv 2603.24733 (2026)](https://arxiv.org/abs/2603.24733v1)
- Two-camera OpenCap reports translational degree-of-freedom MAE of 12.3 mm and an average marker error of 32 mm. — [Uhlrich et al., PLOS Comput Biol 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10586693)

### Inferences
- Implementation: CoM = Σ m_i · r_i / M, where r_i = proximal + ratio_i × (distal − proximal) from de Leva (1996) tables, with separate male and female sets. OpenCap or OpenSim scaled models already compute whole-body CoM from the scaled model's inertial properties. That is the easiest route.
- Position-level CoM error should be in the low-centimetre range, judging by the OpenCap translation errors. Differentiating twice to get acceleration (F = m·a_CoM for GRF) amplifies noise, which is consistent with the 14–36% g errors above. Low-pass filtering (around 6–12 Hz) is required.
- A SMPL mesh with uniform density is an alternative for per-segment mass when body shape varies. I found no validation numbers for it (see Gaps).

### Gaps
- No retrieved study gives RMSE for markerless or monocular de Leva CoM against force-plate-integrated CoM.
- No source retrieved on SMPL-volume CoM accuracy.

## 2. Weight distribution (left/right, front/back) and GRF/joint moments from video

### Takeaway
OpenCap is the best-validated open pipeline. It uses two or more iPhones, HRNet keypoints, an LSTM marker augmenter and a muscle-driven tracking simulation. Against force plates it reports GRF MAE of 6.2% BW (11.4% BW vertical) and joint-moment MAE of 1.2% BW·height. The monocular version (2026) claims GRF accuracy comparable to the two-camera system. Physics-based CV methods (PhysPT, etc.) give plausible forces but have little force-plate validation. Learned GRF regressors depend on datasets such as GroundLink.

### Cited Findings
- **OpenCap (two-camera) validation:** n = 10, two iPhone 12 Pro at ±45°, compared with marker-based mocap and force plates for walking, squats, sit-to-stand and drop jumps. — [Uhlrich et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10586693)
  - Joint angles: MAE 4.5° across 18 rotational DOFs (range 1.7–10.3°).
  - GRF: MAE 6.2% BW averaged over directions (vertical 11.4%, AP 3.5%, ML 3.8%). Walking GRF RMSE 1.5–11.1% BW.
  - Joint moments: MAE 1.2% BW×height. Walking RMSE 0.3–1.7% BW×ht.
  - Knee adduction moment in walking: r² = 0.80, MAE 0.30% BW×ht. Knee extension moment in sit-to-stand: r² = 0.65, MAE 5.5 Nm (0.47% BW×ht).
  - Medial knee contact force: OpenCap detected the same direction of change as mocap, with 16–33% reductions versus 21–46% for mocap.
  - Pipeline: HRNet or OpenPose gives 20 keypoints, which are triangulated. Two LSTMs predict 43 anatomical markers (trained on about 108 h of mocap; test RMSE 8.0 mm body, 15.2 mm arm). A 33-DOF model with 80 lower-limb muscles and 13 torque motors runs a muscle-driven tracking optimal-control problem (CasADi, direct collocation, IPOPT). Filtering is 12 Hz for gait and 30 Hz otherwise.
  - Cameras: three cameras did not improve accuracy; five cut marker error only slightly (29 mm vs 32 mm). Hardware costs $40–700, versus more than $150k for a lab.
  - Compute: about 2 min for kinematics but about 35 min for kinetics per squat trial on one server; 31 h on a 32-thread CPU for a 100-subject study. Kinetics is not real-time.
- **OpenCap Monocular (2026):** a single smartphone video, with WHAM pose refined by optimization, a biomechanically constrained skeleton, then physics simulation plus ML. Joint angle MAE is 4.8°, 48% better than a regression-only CV baseline. Pelvis translation error is 3.4 cm. Walking GRF accuracy is "comparable to or better than" two-camera OpenCap. Knee extension and adduction moments are reported at "clinically meaningful accuracy". I could not retrieve numeric GRF or moment values. — [arXiv 2603.24733](https://arxiv.org/abs/2603.24733v1)
- A separate 2023 markerless-vs-marker study reports joint moment RMSD normalized to BW×height of up to 2.66% (ankle and knee) and up to 7.15% (hip). Only a search snippet was seen; the exact paper was not confirmed. — [PMC10494994 (search result)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10494994)
- **PhysPT (CVPR 2024):** a transformer pretrained self-supervised on mocap only, with a physics-based body model, a contact-force model and force, contact and Euler–Lagrange losses. It can sit on top of any kinematic estimator (monocular video) and output physically plausible motion plus forces. The search results showed no force-plate GRF accuracy numbers. — [Zhang et al., CVPR 2024](https://openaccess.thecvf.com/content/CVPR2024/papers/Zhang_PhysPT_Physics-aware_Pretrained_Transformer_for_Estimating_Human_Dynamics_from_Monocular_CVPR_2024_paper.pdf); [arXiv 2404.04430](https://arxiv.org/abs/2404.04430)
- **GroundLink (SIGGRAPH Asia 2023):** 368 trials, 1.59M frames, 19 movements (locomotion and weight shifts such as tennis swings), 7 subjects. It provides 96-marker mocap plus SMPL with force-plate-measured, per-foot GRF and CoP. The GroundLinkNet baseline predicts GRF and CoP from motion. — [GroundLink project](https://csr.bu.edu/groundlink); [arXiv 2310.03930](https://arxiv.org/html/2310.03930v1)
- A 2026 study of subject-held-out evaluation for deep GRF estimators across two labs flags data leakage and poor cross-lab transfer as problems in learned GRF models. Only the title and snippet were seen. — [arXiv 2611.15966](https://arxiv.org/pdf/2611.15966)
- FootFormer (2025) estimates stability-related quantities (CoP, foot pressure, CoM) from visual input. Only the title and snippet were seen. — [arXiv 2510.19170](https://arxiv.org/html/2510.19170v2)

### Inferences
- Left/right weight distribution in quasi-static stances (squat, surf stance, landing) can come from the horizontal CoM position relative to the two foot contact points. Under statics, F_L/F_R ≈ d_R/d_L, the lever rule. Dynamic tasks need F = m(a_CoM + g) split across contacts, which is underdetermined in double support. OpenCap resolves this with a contact model and muscle-driven optimization; learned methods resolve it from data.
- For an injury-risk product, a reasonable target is OpenCap-level accuracy: about 6% BW GRF MAE and 1% BW·ht moments. That is adequate for comparing within an athlete over time and for asymmetry trends. It is not adequate for absolute peak impact loads (vertical about 11% BW MAE; drop-jump peaks are underestimated by the 30 Hz filtering and video frame rates).
- Learned regressors trained on GroundLink or AddBiomechanics-style data may not transfer to new sports (surf, field sports). Plan subject-held-out and cross-setting validation.

### Gaps
- No retrieved numbers for PhysCap, Neural MoCon or PIP GRF accuracy against force plates.
- No retrieved AddBiomechanics error figures.
- OpenCap Monocular's numeric GRF and moment errors were not retrieved (the PDF was not parseable).

## 3. Plantar / foot pressure from video, and surfboard deck pressure

### Takeaway
Vision-to-pressure work is mostly hands (PressureVision) or pose-from-pressure (Intelligent Carpet, MotionPRO, MMVP). Large paired RGB–plantar-pressure datasets now exist (MotionPRO, 12.4M frames), so learned foot-pressure-from-video is feasible but not yet validated. For surfing, instrumented boards exist (24 FSRs under the feet for CoP; a force platform plus IMU). I found no deck-wide pressure-mapping study or video-to-board-pressure work.

### Cited Findings
- **PressureVision (ECCV 2022):** estimates hand contact pressure from a single RGB image, using a planar pressure array as ground truth (36 participants). It generalizes to unseen people but fails on occluded regions. PressureVision++ (WACV 2024) uses 51 participants and diverse objects. — [arXiv 2203.10385](https://arxiv.org/abs/2203.10385v3); [PressureVision++](https://openaccess.thecvf.com/content/WACV2024/html/Grady_PressureVision_Estimating_Fingertip_Pressure_From_Diverse_RGB_Images_WACV_2024_paper.html)
- **Intelligent Carpet (CVPR 2021):** a piezoresistive mat (over 36 ft², 9,216 sensors, about $100) trained with a camera pose model as supervision. It infers 3D pose from touch alone with mean keypoint localization error under 10 cm. It struggles when limbs are off the floor. — [Luo et al. CVPR 2021](https://openaccess.thecvf.com/content/CVPR2021/html/Luo_Intelligent_Carpet_Inferring_3D_Human_Pose_From_Tactile_Signals_CVPR_2021_paper.html); [MIT News](https://news.mit.edu/2021/intelligent-carpet-gives-insight-human-poses-0624)
- **MotionPRO (CVPR 2025):** 70 subjects aged 17–61, 400 motion types, 12.4M frames with synchronized pressure, RGB and optical mocap. The FRAPPE baseline fuses RGB and pressure for pose with plausible global translation. — [arXiv 2504.05046](https://arxiv.org/html/2504.05046v1)
- MMVP provides dense plantar pressure synchronized with RGBD. Pressure2Motion (CVPR 2026) builds on MotionPRO. — [search summary of MotionPRO and related work](https://arxiv.org/html/2504.05046v1); [Pressure2Motion supp.](https://openaccess.thecvf.com/content/CVPR2026/supplemental/Li_Pressure2Motion_Hierarchical_Human_CVPR_2026_supplemental.pdf)
- **Instrumented surfboards:**
  - de Bona et al. (INESC TEC) used 24 force sensors under the surfer's feet (two Flexiforce matrices) plus an IMU to compute foot placement and CoP in real time. Only preliminary functional tests were reported. — [INESC TEC repository](https://repositorio.inesctec.pt/handle/123456789/6527); [IPP thesis](https://recipp.ipp.pt/bitstreams/0fe8bb14-8d3c-43da-8618-c6aa11188f61/download)
  - Lestrade et al. built a board with an embedded force platform synchronized to an IMU and found the measured efforts consistent with expected behaviour. — [ISBS proceedings](https://ojs.ub.uni-konstanz.de/cpa/article/view/6478/5845)
  - A 2025 study put 4 pressure sensors in a 3D-printed fin and measured periodic lift from side-to-side pressure differences. — [Sci Rep 2025 (PMC11937575)](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11937575/)
  - An IMU-based surf biomechanics study found weight distribution relies mainly on front-leg muscles, with rear-leg moments contributing to stabilization. — [Multibody Syst Dyn 2025](https://link.springer.com/10.1007/s11044-025-10071-3)
  - A patent places the sensor under the front foot as the main steering foot. — [US10780331](https://patentimages.storage.googleapis.com/49/6f/65/92057cec45307e/US10780331.pdf)

### Inferences
- A practical surf pipeline: video pose → CoM → front/back foot load split by the lever rule along the board's long axis (foot positions from keypoints or board detection). Validate with a low-cost FSR or load-cell deck pad (de Bona-style, 2 × 12 sensors) or with waterproofed insoles.
- Learned plantar-pressure-from-video is possible using MotionPRO or MMVP for training, but expect domain shift (wetsuit or barefoot, board compliance, water spray).

### Gaps
- Nothing retrieved on Surfing Australia HPC or Edith Cowan University deck-pressure work.
- No study estimates surfboard deck pressure from video.
- No reported error figures for foot-pressure-from-RGB models.

## 4. Speed estimation (fixed or moving camera, homography, scale objects, drones, water)

### Takeaway
Field sports: detect pitch or court lines → per-frame homography to world coordinates → track foot points → smooth → differentiate. Broadcast-video tracking against a TRACAB multi-camera reference has speed RMSE of 0.34–2.38 m/s (about 1.2–8.6 km/h). Errors grow at sprint speeds. Surfing has GPS benchmarks (peak riding speed around 25 km/h) but no validated video or drone speed method was found.

### Cited Findings
- Commercial CV tracking from broadcast footage versus TRACAB Gen 5: speed RMSE 0.34–2.38 m/s, which converts to about 1.2–8.6 km/h (conversion mine). — [Crang et al., arXiv 2508.19477 (2025)](https://arxiv.org/pdf/2508.19477v1) (from search summary; full PDF not parseable)
- A University of Oslo thesis on speed from football video reported 11.8% mean relative speed error. It is a student thesis. — [Rustebakke 2025](https://home.simula.no/~paalh/students/2025-UiO-OleKristianRustebakke.pdf)
- SportVU optical tracking against VICON underestimated high-speed running (20–25 km/h) by 11.35% and very-high-speed running (over 25 km/h) by 14.31%. — [PMC7064167](https://pmc.ncbi.nlm.nih.gov/articles/PMC7064167)
- Validation guidance is to compare instantaneous position, velocity and acceleration against a reference, not just total distance. — [Linke et al., Sports Eng 2021](https://link.springer.com/article/10.1007/s12283-021-00365-y)
- A broadcast pipeline sanity check: if the number of players projected onto the pitch differs a lot from the true count, the homography is probably wrong. — [Extraction of positional data from broadcast soccer, arXiv 2110.11107](https://arxiv.org/pdf/2110.11107)
- Homography-based player identification in live sports. — [Pandya et al., CVPRW 2023](https://openaccess.thecvf.com/content/CVPR2023W/CVSports/papers/Pandya_Homography_Based_Player_Identification_in_Live_Sports_CVPRW_2023_paper.pdf)
- **Surf speed benchmarks (GPS plus video):**
  - Average peak wave-riding speed was about 20.75 mph (33 km/h) with a maximum of 27.96 mph (45 km/h). — [ScienceDaily 2012](https://sciencedaily.com/releases/2012/07/120723094818.htm)
  - Mean maximal speed was 24.8 km/h at a point break, faster than at a beach break; 41 competitors. — [Farley et al. 2018](https://pubmed.ncbi.nlm.nih.gov/29912078/)
  - Training-session average speed was 52.4 m/min. — [PubMed 24806868](https://www.pubmed.gov/24806868/)
- Drone-camera surf tracking appears only in a patent (GPS supplies speed, the drone supplies video) and in a Red Bull demonstration, not in peer-reviewed validation. — [US9697743](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9697743); [Red Bull Surf Science](https://www.redbull.com/us-en/this-is-what-happens-when-scientist-go-surfing)

### Inferences
- **Fixed camera, flat field:** homography from 4 or more known line intersections; speed error is dominated by keypoint jitter divided by frame interval. Smooth position first (Savitzky–Golay or Kalman) and then differentiate. Report speed over windows of 0.5 s or more.
- **Moving or panning camera:** re-estimate the homography every frame from line detections (sports field registration). Reject frames with high reprojection error.
- **Surf or water (no fixed lines):** use the board's known length as an in-frame scale, but only if the board lies roughly fronto-parallel; otherwise perspective foreshortening biases scale. Drone telemetry (altitude, gimbal pitch, camera intrinsics) gives ground sample distance for nadir shots. Subtract the drone's own GPS velocity from the image-plane velocity (ego-motion compensation). Optical flow on water is unreliable as a static reference because the water surface moves. A GPS watch or board-mounted GPS should be the validation reference.

### Gaps
- No peer-reviewed study validates drone-video surfer speed against GPS.
- No numbers retrieved for basketball court-registration speed accuracy, or for LPS versus video agreement.
- Optical flow on water as a reference was not covered by any retrieved source.

## 5. Acceleration/deceleration and jump height from video

### Takeaway
Jump height from smartphone slow-motion video (flight-time method, as in My Jump 2) is generally valid. Power, force and velocity are less reliable, and one study found poor agreement for flight-time CMJ height. CoM displacement methods do better. Acceleration from video is noisy (see the CoM acceleration errors in Section 1).

### Cited Findings
- MyJump 2 and Jumpo 2 gave valid CMJ and SJ jump height and CMJ mean force. Other variables should be treated with caution. — [PeerJ 2023](https://peerj.com/articles/14558)
- In elite beach volleyball on sand, CMJ height and flight time were valid, but peak power agreement was only moderate (ICC 0.64). — [PMC11104343](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11104343/)
- In young female basketball players, drop-jump height correlated r = 0.99 with a force plate, and the app was valid for interlimb asymmetry. — [PMC11024327](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11024327/)
- Contradicting finding: the flight-time CMJ maximum height showed poor agreement with a force plate (ICC 0.362, bias 12.4 cm), while a marker-displacement-time method was accurate. — [Applied Sciences 2024/2025](https://www.mdpi.com/2076-3417/15/11/6253/pdf)
- OpenPose + de Leva CoM jump height was validated against motion capture. — [Webering et al. CVPRW 2021](https://openaccess.thecvf.com/content/CVPR2021W/CVPM/papers/Webering_Markerless_Camera-Based_Vertical_Jump_Height_Measurement_Using_OpenPose_CVPRW_2021_paper.pdf)
- SportVU underestimated high-speed running by 11–14%, which implies that acceleration and deceleration peaks are also smoothed. — [PMC7064167](https://pmc.ncbi.nlm.nih.gov/articles/PMC7064167)

### Inferences
- Use 120–240 fps capture and automatic takeoff/landing detection from foot keypoints. Compute height both as h = g·t²/8 and as CoM displacement, and cross-check the two.
- Acceleration and deceleration counts from video need conservative smoothing and thresholds, and should be validated against GPS/LPS or IMU.

### Gaps
- No retrieved numbers on video-derived acceleration or deceleration error against GPS or LPS.

## 6. Low-cost hardware for calibration and validation, and sensor fusion

### Takeaway
Moticon OpenGo insoles (16 sensors, 50–100 Hz) are valid for total vertical force at moderate speeds (MAE 4.34 N/kg in jumps; 95% of differences under 12% in running). They underestimate fast impacts and medial–lateral CoP. They suit validating video GRF and weight split, but not impact peaks. DIY FSR or load-cell pads are proven on surfboards.

### Cited Findings
- Moticon insoles in jumping: vertical GRF MAE 4.34 N/kg. AP CoP was acceptable but ML CoP was poor. Force plate data were downsampled to 100 Hz to match. — [Sensors/MDPI 2026](https://www.mdpi.com/1424-8220/26/1/66)
- Running and walking: 95% of insole-to-force-plate differences were under 12%, but peak force and contact time differed significantly, and loading rate resolved poorly at the low sampling rate. — [PubMed 29842825](https://pubmed.ncbi.nlm.nih.gov/29842825/)
- At 50 Hz, mean force showed no significant difference from the force plate, with ICC above 0.994. Specs: 16 cells covering about 65% of the insole area, 0.25 N/cm² resolution, up to 100 Hz. — [J Foot Ankle Res 2015](https://link.springer.com/article/10.1186/s13047-015-0111-8); [PMC5214925](https://pmc.ncbi.nlm.nih.gov/articles/PMC5214925)
- In fast, high-impact motions, OpenGo recorded lower forces and showed latency compared with a 1000 Hz AMTI plate. — [Sensors 2023 (duepublico)](https://duepublico2.uni-due.de/servlets/MCRFileNodeServlet/duepublico_derivate_00078431/sensors-23-04913.pdf)
- A surfboard with 24 Flexiforce FSRs plus an IMU gave real-time CoP. A board-embedded force platform plus IMU produced consistent efforts. — [INESC TEC](https://repositorio.inesctec.pt/handle/123456789/6527); [Lestrade, ISBS](https://ojs.ub.uni-konstanz.de/cpa/article/view/6478/5845)

### Inferences
- Validation stack: two-phone OpenCap-style capture, plus insoles for the GRF and weight-split trend, plus one force plate session if available for absolute calibration. For surfing, add a deck FSR pad and board IMU/GPS. Use a sync event (a clap or jump visible in video and in the sensors) to align timing.
- Fusion: video gives segment kinematics and global position; insoles or pads give contact timing and the load split; an IMU gives high-rate acceleration. A Kalman or complementary filter can combine IMU acceleration with video position for speed.

### Gaps
- XSENSOR insole specs and validation were not retrieved.
- No retrieved study fuses video with IMU or insoles specifically for GRF estimation.
