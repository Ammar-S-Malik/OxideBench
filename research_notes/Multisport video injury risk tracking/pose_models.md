# Markerless Pose / Body-Mesh Estimation and Tracking for Multi-Sport Video Biomechanics (state as of Dec 2026)

Research note scope: 2D pose, 3D pose / human mesh recovery (HMR), multi-person tracking + re-ID, sport-specific domain issues, multi-view vs monocular, and validated joint-angle accuracy vs marker-based mocap. About 17 tool calls were used. Several items had to be left as gaps (see each section). Numbers from secondary summaries are flagged as such.

## 1. Best 2D pose models: keypoint sets, accuracy, speed, licenses

### Takeaway
For a commercial product, the RTMPose / RTMW family (OpenMMLab MMPose, Apache-2.0 code) gives the best mix of accuracy, speed and licensing. RTMW-l/x reaches about 70 AP on COCO-WholeBody (133 keypoints), and RTMPose-m reaches 75.8 COCO AP at more than 90 FPS on CPU. Meta's Sapiens / Sapiens2 is the accuracy and density leader (308 keypoints, up to 4K input). Its custom license must be read before any commercial use. Ultralytics YOLO-pose is AGPL-3.0, so closed or SaaS products need a paid Enterprise license.

### Cited Findings
- RTMPose-m: 75.8% AP on COCO, with 90+ FPS on an Intel i7-11700 CPU and 430+ FPS on a GTX 1660 Ti GPU (2023) — [RTMPose paper](https://arxiv.org/pdf/2303.07399)
- RTMW (2024) is a whole-body model with 133 COCO-WholeBody keypoints. RTMW-l is described as the first open-source model above 70 mAP on COCO-WholeBody (reported as 70.1 to 70.2). For comparison, DWPose-l scores 66.5 and RTMW-m (256x192) scores 58.0 — [RTMW paper](https://arxiv.org/pdf/2407.08634); [RTMW alphaxiv](https://www.alphaxiv.org/abs/2407.08634); [HF model card rtmw-l-384x288](https://huggingface.co/akore/rtmw-l-384x288)
- RTMW is slightly slower than RTMPose because of an extra module. In one CPU timing table, RTMW-l takes about 47.6 ms and RTMPose-l about 44.6 ms at 384x288 — [RTMW paper](https://arxiv.org/pdf/2407.08634); [HF fastforks/rtmpose](https://huggingface.co/fastforks/rtmpose)
- DWPose (2023) uses two-stage distillation for whole-body pose and is a predecessor of RTMW — [DWPose paper](https://arxiv.org/pdf/2307.15880)
- RTMPose/RTMW code is Apache-2.0 through MMPose. Third-party pages warn that the checkpoints are trained on COCO and AI Challenger data and that some HF repackagings are "research-use" packages, so weights and training-data terms need legal review — [HF fastforks/rtmpose](https://huggingface.co/fastforks/rtmpose); [Forasoft 2026 comparison blog](https://www.forasoft.com/learn/ai-for-video-engineering/articles-ai/openpose-mediapipe-rtmpose-pose-tracking)
- A 2026 blog (secondary source) lists ViTPose/ViTPose++ as Apache-2.0, 17 body keypoints (more in ViTPose++), and suited to GPU servers — [Forasoft blog](https://www.forasoft.com/learn/ai-for-video-engineering/articles-ai/openpose-mediapipe-rtmpose-pose-tracking)
- Sapiens-2B reaches 74.4 AP on COCO-WholeBody val, using more than 2B parameters — cited in [SDPose (2025)](https://arxiv.org/pdf/2509.24980)
- Sapiens (v1, 2024): sizes 0.3B, 0.6B, 1B and 2B, natively trained at 1024x1024 with patch size 16. The license is a custom "LICENSE" file, with Apache-2.0 parts derived from other projects — [Sapiens GitHub](https://github.com/facebookresearch/sapiens)
- Sapiens2 was released on 24 Apr 2026. It predicts 308 whole-body keypoints and comes in 0.1B, 0.4B, 0.8B, 1B, 1B-4K and 5B sizes. Most models are trained at 1024x768, and the 4K variant at 4096x3072. It uses a custom "Sapiens2 License" — [Sapiens2 GitHub](https://github.com/facebookresearch/sapiens2)
- Ultralytics YOLO11-pose (17 COCO keypoints): the checkpoints are AGPL-3.0. Trained models are AGPL by default, and you must either open-source the whole project under AGPL or buy an Enterprise License. The network clause applies to SaaS — [Qualcomm AI Hub YOLO11-pose](https://aihub.qualcomm.com/compute/models/yolov11_pose); [Ultralytics license](https://ultralytics.com/license); [Ultralytics blog](https://www.ultralytics.com/blog/is-yolo-free-for-commercial-use); [Mixpeek catalog](https://mixpeek.com/models/yolo11-pose.md)
- Accuracy alternatives in 2026 research: CIGPose (Mar 2026), a graph-NN whole-body model — [CIGPose](https://arxiv.org/pdf/2603.09418). SDPose (2025) uses diffusion priors for out-of-domain robustness, which is relevant to unusual sports imagery — [SDPose](https://arxiv.org/pdf/2509.24980)

### Inferences
- Default commercial pick: RTMDet/RTMO plus RTMPose (body, 17 keypoints) or RTMW (133 keypoints, which adds feet, hands and face). Foot keypoints matter for ankle angles and are included in COCO-WholeBody. ViTPose is the high-accuracy Apache alternative on a GPU server.
- Sapiens/Sapiens2 is the best candidate for high-resolution drone and broadcast crops where dense keypoints help. Its license (likely non-commercial, CC-BY-NC-style, which is NOT verified here) is the deciding factor.
- Avoid Ultralytics in a closed commercial product unless you buy an enterprise license.
- OpenPose (background, 2017-2019) carries a non-commercial academic license and is outdated in accuracy. MediaPipe/BlazePose (33 keypoints, Apache-2.0) is single-person and mobile-oriented, which does not suit multi-person team sports. Both points come from background knowledge and were not re-verified in this pass.

### Gaps
- No primary license text was retrieved for Sapiens or Sapiens2. Need to read the LICENSE files. I believe v1 is CC BY-NC 4.0, but this is unverified.
- No ViTPose/ViTPose++ COCO AP numbers were retrieved from a primary source. From background knowledge, ViTPose-G reaches about 81 AP on COCO test-dev, which is unverified.
- No Sapiens2 benchmark numbers were found on the repo page.
- MediaPipe/BlazePose and OpenPose accuracy and license were not verified in this pass.

## 2. Best 3D pose / human mesh recovery (camera vs world frame, moving cameras, licenses)

### Takeaway
For moving or panning cameras (drone, broadcast), use a world-grounded video method. PromptHMR-Vid and TRAM lead on EMDB-2 world-frame error, GVHMR is strong and fast, and WHAM trails. For per-frame mesh quality, SAM 3D Body (Meta, CVPR 2026) and CameraHMR are state of the art, at about 34-35 mm PA-MPJPE on 3DPW. Licensing is the critical issue. Almost all of these methods output SMPL/SMPL-X, whose license is non-commercial and even forbids training commercial networks. Commercial SMPL use requires a Meshcapade license, or else switching to Meta's MHR or NAVER's Anny (Apache-2.0).

### Cited Findings
- On the EMDB-2 world-frame leaderboard (Apr 2025 entries), W-MPJPE / WA-MPJPE in mm: PromptHMR-Vid 216.5 / 71.0, TRAM 222.4 / 76.4, GVHMR 276.5 / 111.0, WHAM 354.8 / 135.6. Caveat: the source protocol of these W-MPJPE values was not confirmed — [Wizwand SOTA EMDB-2](https://www.wizwand.com/sota/human-motion-estimation-in-world-coordinates-on-emdb-2-24-joints-test)
- GVHMR (gravity-view coordinates, SIGGRAPH Asia 2024) reports W-MPJPE of 126.3 mm on RICH vs WHAM's 184.6, and WA-MPJPE of 111.0 vs 135.6 on EMDB-2. Using estimated camera rotations costs GVHMR only 1.6 mm but costs WHAM 19.5 mm, which makes GVHMR robust to camera-motion error — [GVHMR arXiv](https://arxiv.org/html/2409.06662v1); [alphaxiv overview](https://alphaxiv.org/overview/2409.06662v1)
- PromptHMR combines its temporal model with metric SLAM (following TRAM) for world coordinates. It uses DINOv2 features and ground-truth focal length in its protocol, so its numbers are not strictly comparable to methods built on HMR2.0 features (WHAM, GVHMR, WATCH) — [WATCH 2025](https://arxiv.org/pdf/2509.04600); [PromptHMR arXiv](https://arxiv.org/pdf/2504.06397v2.pdf)
- GVHMR is single-person and does not compose with visual odometry. A 2026 diagnostic study had to extend it for multi-person use. The study benchmarks TRAM, GVHMR, PromptHMR and HAC under *high camera dynamics*, which is directly relevant to drone and broadcast panning — [Diagnostic study arXiv 2610.19729](https://arxiv.org/pdf/2610.19729)
- Other world-grounded or online methods: WHAC (2024, joint humans and cameras) — [WHAC](https://arxiv.org/pdf/2403.12959). WATCH (2025) — [WATCH](https://arxiv.org/pdf/2509.04600). OnlineHMR (CVPR 2026), for online or streaming world-grounded HMR — [OnlineHMR](https://arxiv.org/pdf/2603.17355). ExMR (Oct 2026) refines extremity (hands and feet) motion — [ExMR](https://arxiv.org/pdf/2610.26213)
- SAM 3D Body (3DB; Meta, arXiv Feb 2026, CVPR 2026 oral) is a promptable single-image full-body HMR (body, hands, feet). It accepts 2D keypoint and mask prompts and introduces the Momentum Human Rig (MHR), which decouples skeleton from surface shape. Variants are 3DB-H (ViT-H, 632M) and 3DB-DINOv3 (840M) — [arXiv 2602.15989](https://arxiv.org/abs/2602.15989v1); [CVPR 2026 oral](https://cvpr.thecvf.com/virtual/2026/oral/40311); [papernotes summary](https://en.papernotes.org/CVPR2026/human_understanding/sam_3d_body_robust_full-body_human_mesh_recovery/)
- An independent re-run of 3DB gives 33.7 mm PA-MPJPE and 55.1 mm MPJPE on 3DPW, and 31.3 PA-MPJPE on RICH. CameraHMR is reported at 35.1 PA-MPJPE on 3DPW and 70.3 MPJPE on EMDB in the 3DB comparison. The PHD paper's own protocol gives CameraHMR 38.5 on 3DPW and 43.3 on EMDB (PA). Protocols differ, so compare with care — [Fast and Accurate Body Estimation 2611.25801](https://arxiv.org/pdf/2611.25801); [papernotes 3DB](https://en.papernotes.org/CVPR2026/human_understanding/sam_3d_body_robust_full-body_human_mesh_recovery/); [PHD 2508.21257](https://arxiv.org/pdf/2508.21257)
- Fast SAM 3D Body (Mar 2026) runs about 4.6x faster than 3DB while staying within 0.3 mm on PA-MPJPE — [Fast SAM 3D Body](https://arxiv.org/pdf/2603.15603). InstantHMR (Nov 2026) is a real-time phone HMR — [InstantHMR](https://arxiv.org/pdf/2611.09195)
- Licenses for SAM 3D Body: the checkpoints and code are under the "SAM License". Secondary mirrors summarise it as royalty-free commercial use allowed, with prohibited uses such as military, weapons and espionage. The MHR body model is described as Apache-2.0 / "industry-friendly". Verify both against Meta's text — [SAM 3D GitHub](https://github.com/facebookresearch/sam-3d); [MHR paper 2511.15586](https://arxiv.org/pdf/2511.15586v3); [HF mirror](https://huggingface.co/Blendcap/sam-3d-body)
- The SMPL-X license covers non-commercial research, education and art only, and it *prohibits using the model to train networks for commercial purposes*. Commercial licensing goes through Meshcapade at about EUR 2,000/yr (micro companies) or EUR 10,000/yr (SMEs), with enterprise pricing on request. Meshcapade's R&D license does not allow commercialisation — [SMPL-X model license](https://smpl-x.is.tue.mpg.de/modellicense.html); [Meshcapade body models](https://meshcapade.com/assets/body-models)
- An unverified third-party blog claims Epic Games acquired Meshcapade in 2026 — [dev.to blog](https://dev.to/arkadiuss/a-3d-body-scan-for-nine-cents-without-smpl-4me1)
- Anny (NAVER Labs Europe, Nov 2025) is a parametric body model for all ages, with model and code under Apache-2.0. HMR models trained with Anny reach competitive accuracy. Its *SMPL-X-compatible topology download is non-commercial only*. It uses CC0 MakeHuman assets — [Anny arXiv](https://arxiv.org/html/2511.03589v2); [NAVER blog](https://europe.naverlabs.com/blog/anny-a-free-to-use-3d-human-parametric-model-for-all-ages/); [PyPI anny](https://pypi.org/project/anny/)

### Inferences
- Recommended commercial-safe HMR path: SAM 3D Body / Fast-3DB (MHR output) for per-frame mesh, plus a world-grounding stage (SLAM or gravity-view as in TRAM/GVHMR). The world-grounding stage would have to be re-trained on MHR or Anny instead of SMPL, because GVHMR, WHAM, TRAM, PromptHMR, HMR2.0, CameraHMR and MotionBERT-mesh all depend on SMPL weights and training data. Otherwise, budget for a Meshcapade license.
- World-frame errors of about 200+ mm W-MPJPE (EMDB-2) mean global trajectory is far less reliable than local joint angles. For joint angles, camera-frame or local PA metrics (about 30-55 mm) are more relevant.
- Monocular HMR outputs a template-skeleton pose, not anatomically calibrated joint centres. Joint angles still need biomechanical model fitting (for example OpenSim, as in OpenCap/Pose2Sim).

### Gaps
- No primary numbers were retrieved for WHAM, TRAM, GVHMR or SMPLer-X on 3DPW PA-MPJPE, or for MotionBERT on H36M.
- No unified-protocol comparison of all world-frame methods was found. The 2610.19729 diagnostic study likely has one but was not fetched.
- The exact SAM License and MHR license text was not read from primary sources.
- ATLAS (a Meta body model mentioned in the brief) was not researched. MHR appears to be Meta's released model.

## 3. Multi-person tracking and re-ID in team sports; jersey numbers

### Takeaway
Sports pipelines follow a modular pattern: a detector, a tracker in the SORT family (DeepSORT, ByteTrack, BoT-SORT style) with re-ID, team clustering, and jersey-number OCR. These are benchmarked by SoccerNet Game State Reconstruction (GS-HOTA). Since 2025, vision-language models are being used for jersey and role recognition.

### Cited Findings
- SoccerNet GSR (CVPRW 2024) is a dataset of 200 clips with more than 2.36M athlete positions annotated with role, team and jersey number. It introduces the new GS-HOTA metric and the first end-to-end GSR baseline — [SoccerNet GSR](https://arxiv.org/html/2404.11335v1); [CVPRW paper](https://openaccess.thecvf.com/content/CVPR2024W/CVsports/papers/Somers_SoccerNet_Game_State_Reconstruction_End-to-End_Athlete_Tracking_and_Identification_on_CVPRW_2024_paper.pdf)
- The 2024 GSR challenge winner (Golovkin et al.) split the pipeline into detection and tracking, pitch localisation, team recognition, and jersey number detection. They used fine-tuned YOLOv5m, a SegFormer camera-calibration model, DeepSORT-based tracking with re-ID, and jersey recognition — [From Broadcast to Minimap 2025](https://arxiv.org/html/2504.06357v1)
- 2025 challenge entries include LLaMA-3.2-Vision prompted to estimate role, jersey number and colour — [SoccerNet 2025 results](https://arxiv.org/pdf/2508.19182)
- Jersey number methods fall into two groups: adapted general OCR, and custom sport-specific digit detectors (for example a dedicated digit detector whose digits are merged into numbers) — [SoccerNet 2024 results](https://arxiv.org/pdf/2409.10587); [GSR paper](https://arxiv.org/html/2404.11335v1)

### Inferences
- For biomechanics, identity continuity matters more than minimap accuracy. A tracker with appearance re-ID, plus jersey OCR as the long-term ID anchor, is the pragmatic stack. SAM 2-style mask propagation can then refine per-athlete masks, which also serve as prompts for SAM 3D Body.

### Gaps
- No sourced quantitative comparison of ByteTrack, BoT-SORT, OC-SORT, Deep-OC-SORT or SAM 2 / SAMURAI on SportsMOT or SoccerNet-tracking was retrieved. Background knowledge, unverified: ByteTrack and OC-SORT are MIT-licensed, BoT-SORT is MIT, SAM 2 is Apache-2.0, and OC-SORT's motion model was designed for nonlinear sports motion. Needs a follow-up search.
- No American football or basketball-specific tracking benchmarks were retrieved (for example NBA or NFL datasets).

## 4. Domain issues: drone/surfing, motion blur, small players, frame rate and resolution

### Takeaway
No peer-reviewed paper combines markerless pose with drone footage of surfers. The closest analogues are aerial-view pose (FlyPose 2026) and drone swimming analytics (WACV 2026). Validation studies use high frame rates (100-200 Hz), 1080p and fast shutter speeds. No controlled sensitivity study of frame rate or resolution versus joint-angle error was found.

### Cited Findings
- FlyPose (Jan 2026) is a lightweight top-down pipeline for onboard drone pose estimation and comes with a small aerial pose dataset. Overhead views hide face and leg keypoints and distort body proportions — [FlyPose](https://arxiv.org/html/2601.05747v2)
- Dronaquatics (WACV 2026) does real-time swimming analytics from overhead drone footage (pose, stroke count and speed) without wearables. It is the closest analogue to surfing — [Dronaquatics](https://openaccess.thecvf.com/content/WACV2026/papers/Tran_Dronaquatics_Real-time_Swimming_Analytics_Using_Drone_Captured_Imagery_WACV_2026_paper.pdf)
- AirPose (2022, background) is multi-UAV markerless 3D mocap outdoors — [AirPose](https://arxiv.org/abs/2201.08093v2)
- An FAU master's thesis (2024) on 2D/3D surfing pose found that adding IMU data did not clearly improve 3D accuracy — [FAU thesis](https://mad.tf.fau.de/files/2024/11/MA_Thesis_master_IM.pdf)
- A non-peer-reviewed portfolio project used YOLO-pose and RTMO with temporal filtering for surf pose and maneuver classification, and claims robustness to spray and occlusion — [portfolio](https://muntahashams.github.io/portfolio/projects/surfing-pose-maneuver-classification)
- Sprint video (VideoRun2D, 2024): a MoveNet-based pipeline had 3.2-5.5 degrees joint-angle error vs manual labels across 40 sprint videos. CoTracker was found not viable for sprint kinematics — [VideoRun2D](https://arxiv.org/pdf/2409.10175)
- Validation setups use 100 Hz at 1080p for markerless cameras, or 200 Hz frame-locked for sprint. They recommend minimising shutter time to reduce motion blur, and note that faster cameras better freeze fast motion — [PMC10796501](https://pmc.ncbi.nlm.nih.gov/articles/PMC10796501); [Frontiers 2023](https://www.frontiersin.org/journals/sports-and-active-living/articles/10.3389/fspor.2023.1298003/pdf); [PMC10494994](https://pmc.ncbi.nlm.nih.gov/articles/PMC10494994)
- 2025 work compares visual trackers for running biomechanics — [arXiv 2505.04713](https://arxiv.org/html/2505.04713v1)

### Inferences
- Practical spec (inferred from validation setups, not from a controlled study): at least 100-120 fps (240 fps for sprint, cuts or surf turns), 1080p minimum (4K for drone or wide broadcast so the athlete spans enough pixels), and a fast shutter (about 1/1000 s outdoors). Broadcast 25/30/50/60 fps with small players will limit joint-angle accuracy. Upsampled crops plus high-resolution models (Sapiens2-4K, RTMW-384) help.
- For surfing: overhead drone angles degrade lower-limb keypoints (FlyPose). Prefer oblique or side drone angles, and use temporal smoothing and interpolation through spray occlusions.

### Gaps
- No controlled frame-rate or resolution sensitivity study for joint-angle accuracy was found.
- No sourced quantification of water or spray occlusion effects, or of small-player (under about 50 px) keypoint accuracy in broadcast footage.

## 5. Multi-view vs monocular: OpenCap, Theia3D, Pose2Sim accuracy

### Takeaway
Calibrated multi-view triangulation plus musculoskeletal fitting (Pose2Sim, OpenCap, Theia3D) gives roughly 3-6 degrees mean error for lower-limb sagittal angles in gait, running and cycling. Transverse-plane rotations and hip flexion remain the weak points. Monocular in-the-wild methods have not been validated to this level.

### Cited Findings
- Pose2Sim (Pagnon et al., *Sensors* 2022; open-source, BSD-3 per background, unverified) tested 1 participant against marker-based capture. Mean joint-angle error was about 3.0 degrees (walking), 4.1 (running) and 4.0 (cycling). Sagittal CMC was above 0.9, except a systematic 15-degree hip offset in running (CMC 0.65) and an occluded ankle in cycling (CMC 0.75) — [Pose2Sim Part 2, Sensors](https://www.mdpi.com/1424-8220/22/7/2712); [PMC9002957](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9002957/)
- OpenCap (2 smartphones plus OpenSim): a 2026 review reports about 5.8 degrees overall RMSE in gait. A frontal-hip functional-task study reports RMSE below 6 degrees. A secondary citation gives a knee MAE of about 4.1 degrees (2.3-6.6) in walking — [JMIR 2026](https://www.jmir.org/2026/1/e91609/PDF); [PMC12416023](https://pmc.ncbi.nlm.nih.gov/articles/PMC12416023); [PMC10494994](https://pmc.ncbi.nlm.nih.gov/articles/PMC10494994)
- An earlier two-smartphone markerless study gave about 5 degrees average RMSE across 9 lower-body angles — cited in [PMC10494994](https://pmc.ncbi.nlm.nih.gov/articles/PMC10494994)
- In OpenCap cycling (Kakavand et al., 2024 preprint), joint reaction force RMSE was 13.7-37.7 %BW. Joint-angle values were not extracted — [arXiv 2409.03766](https://arxiv.org/abs/2409.03766v3)

### Inferences
- If accurate angles are needed in controlled settings (training sessions, combine-style testing), use 2+ calibrated synchronised cameras with Pose2Sim or OpenCap. Monocular HMR should be treated as screening-grade for in-game broadcast or drone footage.

### Gaps
- OpenCap's original 2023 validation paper (Uhlrich et al., PLOS Comput Biol) was not fetched directly. Its per-joint numbers came only from secondary citations.
- No OpenCap or Pose2Sim validations were found for high-velocity sport movements (cutting, tackling, surfing).

## 6. Measured joint-angle accuracy: markerless vs marker-based (per joint and plane)

### Takeaway
Across validated systems, sagittal-plane lower-limb angles typically agree within about 3-6 degrees RMSE, and frontal-plane angles are similar or better in magnitude because their range is small. Transverse-plane rotations (hip and knee internal/external rotation) and hip flexion show the poorest agreement, with differences up to about 10 degrees or more. The literature also shows errors up to 30 degrees in some pipelines and tasks.

### Cited Findings
- Theia3D in children and adults vs a conventional marker gait model: significant differences at most joints and planes, with RMSD up to 8.5 degrees sagittal, 5.3 degrees frontal and 10.2 degrees transverse — [LJMU Theia3D vs CGM](https://researchonline.ljmu.ac.uk/id/eprint/27367/1/Comparison%20of%20Theia3D%20and%20the%20conventional%20gait%20model%20in%20typically%20developing%20children%20and%20adults%20in%20a%20clinical%20gait%20laboratory.pdf)
- A systematic review (16 studies) found pooled lower-limb kinematics reasonably accurate, but hip flexion/extension and transverse-plane rotations showed poor accuracy — [AUT review](https://openrepository.aut.ac.nz/bitstreams/33a246d6-3e40-450d-bffd-aea55a299f74/download)
- Kanko et al. 2021 (Theia3D, background) found markerless data comparable to marker-based data in sagittal, frontal and transverse planes, with repeatable inter-session kinematics — cited in [Frontiers Hum Neurosci 2022](https://www.frontiersin.org/articles/10.3389/fnhum.2022.867474/full)
- A 2026 jumping study (another markerless system) reported 3.29 ± 2.36 degrees mean RMSE after bias adjustment. A review notes joint-angle discrepancies of up to 30 degrees in some cases across markerless pipelines — [PMC10494994](https://pmc.ncbi.nlm.nih.gov/articles/PMC10494994); [JMIR 2026](https://www.jmir.org/2026/1/e91609/PDF)
- Pose2Sim: about 3-4 degrees mean, with a 15-degree systematic hip offset in running — [Pose2Sim Part 2](https://www.mdpi.com/1424-8220/22/7/2712)
- OpenCap: about 5.8 degrees overall gait RMSE — [JMIR 2026](https://www.jmir.org/2026/1/e91609/PDF)
- Sprint 2D monocular (VideoRun2D): 3.2-5.5 degrees vs manual labels — [VideoRun2D](https://arxiv.org/pdf/2409.10175)

### Inferences
- An injury-risk system should report confidence per plane. Knee and hip flexion and frontal-plane knee valgus are feasible within about 5 degrees under good multi-view conditions. Hip and knee transverse rotation should be flagged as low-confidence. Systematic offsets (for example the 15-degree hip offset) suggest using within-athlete change over time rather than absolute thresholds.
- Monocular, broadcast and drone pipelines will likely exceed these errors. No validation numbers were found for them, so they need in-house validation against mocap.

### Gaps
- No per-joint upper-body (shoulder, elbow) markerless vs marker validation numbers were retrieved. These matter for football throwing and basketball shooting.
- Primary Kanko 2021 tables were not fetched, so per-plane values for Theia3D's developer validation are missing.
- No validation study of monocular SMPL- or MHR-based HMR joint angles vs mocap in sport was found.
