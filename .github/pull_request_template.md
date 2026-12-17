<!-- Please write this in your own words, not with an AI tool. -->

## What this changes

## For a new or changed task

- [ ] The task is original, or adapted from a freely licensed source named in `source`
- [ ] `prompt.md` states everything the hidden tests check
- [ ] `oxb-grade lint tasks` and `oxb-grade check tasks/<category>/<id>` pass locally
- [ ] I tried at least one wrong-but-plausible solution and the tests catch it
- [ ] `ai_assisted` is set correctly, and I have read every line
- [ ] I won't post the task's tests or reference solution anywhere else

## For grader, harness or image changes

- [ ] `cargo test` and `cargo clippy --all-targets` pass
- [ ] This changes how answers are scored (if so, say how)
