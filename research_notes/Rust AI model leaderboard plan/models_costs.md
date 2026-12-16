# Model access and cost for a Rust coding leaderboard (observed 2026-12-16)

All prices are USD per million tokens (MTok), from pages fetched on 2026-12-16 unless marked otherwise. Prices change often, so re-check them before any run. "UNVERIFIED" means the figure comes from an aggregator or reseller, not the model maker's own pricing page.

## Q1. Which models should a Dec 2026 coding leaderboard include (IDs, release dates)?

### Takeaway
Each of the four big closed labs now offers a top tier, a mid tier and a cheap tier. A good lineup is about 15 to 20 models: 2 or 3 per closed lab, plus the main open-weight families (DeepSeek V4.x, Qwen4/Qwen3.x, Kimi K3.x, GLM 5.x, MiniMax M3.x, Mistral Large 4). None of the pages fetched gave release dates. Exact model IDs are below.

### Cited Findings
**Anthropic** ([Claude pricing docs](https://platform.claude.com/docs/en/about-claude/pricing)):
- Claude Fable 5.2: $8 input / $40 output. Cache hit $0.20 (0.025x input). Batch $4 / $20. Claude Mythos 5.2 has the same price but is limited to verified organizations.
- Claude Opus 5.5: $4 / $20. Cache hit $0.20 (0.05x). Batch $2 / $10.
- Claude Sonnet 5.5: $2 / $10. Cache hit $0.10. Batch $1 / $5.
- Claude Sonnet 5: $2 / $10. This launched as an introductory price and is now the standard price.
- Claude Haiku 5.5: $0.10 / $0.50 for prompts up to 100k tokens, and $0.50 / $2.50 above that. Batch $0.05 / $0.25.
- Older models still listed: Opus 5 and Opus 4.5 through 4.8 at $5 / $25, Sonnet 4.6 at $3 / $15, Haiku 4.5 at $1 / $5.
- Claude 4.7 and later models use a newer tokenizer that produces about 30% more tokens for the same text. This raises the real cost compared with older models and other vendors.
- OpenRouter slugs: `anthropic/claude-opus-5.5`, `anthropic/claude-sonnet-5.5`, `anthropic/claude-haiku-5.5`, `anthropic/claude-fable-5.2`. Prices there match first-party. Source: [OpenRouter programming models](https://openrouter.ai/models?order=top-weekly&categories=programming).

**OpenAI** ([OpenAI API pricing](https://developers.openai.com/api/docs/pricing), standard rates for prompts up to 272k tokens):

| Model ID | Input | Cached input | Output | Batch (in / out) |
|---|---|---|---|---|
| `gpt-6.3-astra` | $8 | $0.40 | $40 | $4 / $20 |
| `gpt-6.2-astra` | $8 | $0.40 | $40 | $4 / $20 |
| `gpt-6.2-sol` | $2 | $0.10 | $10 | $1 / $5 |
| `gpt-6.1-sol` | $2 | $0.10 | $10 | $1 / $5 |
| `gpt-6.1-terra` | $1 | $0.05 | $5 | $0.50 / $2.50 |
| `gpt-6-astra` | $10 | $1.00 | $50 | $5 / $25 |
| `gpt-6-sol` | $2 | $0.20 | $10 | $1 / $5 |
| `gpt-6-luna` | $0.10 | $0.01 | $0.50 | $0.05 / $0.25 |
| `gpt-5.6-sol` | $5 | $0.50 | $30 | $2.50 / $15 |
| `gpt-5.6-terra` | $2 | $0.20 | $12 | $1 / $6 |
| `gpt-5.6-luna` | $0.20 | $0.02 | $1.20 | $0.10 / $0.60 |
| `gpt-5.5` | $5 | $0.50 | $30 | $2.50 / $15 |
| `gpt-5.5-pro` | $30 | n/a | $180 | $15 / $90 |
| `gpt-5.4` | $2.50 | $0.25 | $15 | $1.25 / $7.50 |
| `gpt-5.3-codex` | $1.75 | $0.175 | $14 | not listed |

- Prompts over 272k tokens are billed at higher "Long" rates. For `gpt-6.3-astra` that is $16 / $60. Source: [OpenAI API pricing](https://developers.openai.com/api/docs/pricing).
- Background requests on gpt-6.3-astra, gpt-6.2-astra, gpt-6.2-sol, gpt-6.1-terra and gpt-6-luna get 30% off with a 2-hour window, or 40% off with an 8-hour window. Flex pricing equals Batch pricing on most models, but the 6.2 and 6.3 models do not support Flex. Source: [OpenAI API pricing](https://developers.openai.com/api/docs/pricing).
- The ChatGPT plan page lists the same model family: GPT-6.3 Astra, 6.2 Astra and Sol, 6.1 Sol and Terra, 6 Astra, Sol and Luna. Source: [openai.com/api/pricing](https://openai.com/api/pricing), which now serves ChatGPT Business plan pricing.

**Google** ([Gemini API pricing](https://aistudio.google.com/docs/pricing)):

| Model ID | Input | Output | Batch (in / out) | Cached input |
|---|---|---|---|---|
| `gemini-4-carbon` | $4.00 | $20.00 | $2 / $10 | $0.20 (implicit caching only) |
| `gemini-4-neon` | $3.00 | $15.00 | $1.50 / $7.50 | $0.15 |
| `gemini-4-hydrogen` | $1.50 | $7.50 | $0.75 / $3.75 | $0.075 |
| `gemini-3.8-flash` | $0.75 | $3.75 | $0.375 / $1.875 | $0.075 |
| `gemini-3.1-pro-preview` | $2 (≤200k tokens) | $12 | $1 / $6 | $0.20 |
| `gemini-3.5-flash-lite` | $0.30 | $2.50 | $0.15 / $1.25 | $0.03 |

- `gemini-3.8-flash` prices double from 2027, to $1.50 input and $7.50 output.
- From January 12, 2027, cache writes on all Gemini 4 models will cost 1.25x the input price, and cache reads will cost 0.05x.

**xAI** ([Grok models](https://docs.grok.com/docs/models)). Prices are for prompts under 200k tokens; at 200k or more, all prices double.

| Model ID | Context | Input | Cached input | Output |
|---|---|---|---|---|
| `grok-4.7` | 500k | $2.00 | $0.50 | $6.00 |
| `grok-4.6` | 500k | $2.00 | $0.50 | $6.00 |
| `grok-4.5` | 500k | $2.00 | $0.30 | $6.00 |
| `grok-4.3` | 1M | $1.25 | $0.20 | $2.50 |
| `grok-4.20-0309-reasoning` | 1M | $1.25 | $0.20 | $2.50 |
| `grok-4.20-0309-non-reasoning` | 1M | $1.25 | $0.20 | $2.50 |

- Grok 4.7's knowledge cut-off is May 2026. The page says batch support varies by model and lists no batch discount.

**DeepSeek** ([DeepSeek pricing](https://api-docs.deepseek.com/quick_start/pricing)):
- `deepseek-v4-pro` (DeepSeek-V4-Pro-0813), peak prices: cache-miss input $1.32, cache-hit input $0.044, output $3.96.
- `deepseek-flash` (DeepSeek-V4.1-Flash-1214), peak prices: cache-miss input $0.30, cache-hit input $0.006, output $1.20.
- Off-peak prices are 50% of peak. Peak hours are 01:00–04:00 and 06:00–10:00 UTC on weekdays. Both models default to thinking mode. They have a 1M-token context and up to 384k output tokens.

**Other open-weight models.** None of these were checked against the maker's own pricing page:
- OpenRouter slugs and prices: `deepseek/deepseek-v4.1-flash-1214` ($0.036 / $0.50), `z-ai/glm-5.3` ($0.0697 / $1.40), `z-ai/glm-5.4` ($1.20 / $4), `z-ai/glm-5.3-flash`, `moonshotai/kimi-k3.1-pro` ($0.21 / $8.10), `minimax/minimax-m3.1-flash` ($0.075 / $0.30), `qwen/qwen4-35b-a3b` ($0.024 / $0.144), `xiaomi/mimo-v2.6-flash`, `amazon/ergo-1.0`. Source: [OpenRouter programming models](https://openrouter.ai/models?order=top-weekly&categories=programming).
- On that page, only Kimi K3.1 Pro, Qwen4 35B A3B, MiMo and Ergo are explicitly labelled open-weight. The licences of the DeepSeek and GLM models are not stated there.
- Together AI serverless prices: GLM-5.3 $1.26 / $3.96; Kimi K3.1 Pro $2 / $10; Kimi K3 $3 / $15; DeepSeek V4.1 Flash 1214 $0.24 / $0.96; Qwen4 Max $1.50 / $4.50; Qwen3.7-Max $2.50 / $7.50; Qwen3.7-Plus $0.32 / $1.28; MiniMax M3.1 Flash $0.15 / $0.60; Qwen3.5 9B $0.17 / $0.25. Source: [Together pricing](https://www.together.ai/pricing).
- **Mistral:**
  - Devstral 2 (`devstral-2512`) retired on Jul 31, 2026, and Codestral (`codestral-2508`) retires on Dec 31, 2026.
  - Mistral Large 4 (v26.10) is described as "Our most capable model for agentic coding", but the page gives no API ID.
  - Mistral Medium 3.5 is `mistral-medium-3-5`.
  - The page gives no prices or licence details.
  - Source: [Mistral models overview](https://docs.mistral.ai/getting-started/models/models_overview/).
- **Llama and gpt-oss:** neither appears in the OpenRouter programming top 30 or in Together's serverless price list. Sources: [OpenRouter](https://openrouter.ai/models?order=top-weekly&categories=programming), [Together](https://www.together.ai/pricing).

### Inferences
- **Suggested core lineup of 19 models:**
  - Anthropic: Fable 5.2, Opus 5.5, Sonnet 5.5, Haiku 5.5.
  - OpenAI: gpt-6.3-astra, gpt-6.2-sol, gpt-6.1-terra, gpt-6-luna, plus gpt-5.3-codex as a coding-specialist reference.
  - Google: gemini-4-carbon, gemini-4-neon, gemini-3.8-flash.
  - xAI: grok-4.7.
  - Open-weight: deepseek-v4-pro, deepseek-flash, Kimi K3.1 Pro, GLM 5.3 or 5.4, Qwen4 Max or Qwen4-35B-A3B, MiniMax M3.1 Flash.
  - Mistral Large 4 can be added once its ID and price are confirmed.
- Llama no longer appears among the leading coding models on aggregators. Including it is optional.

### Gaps
- No release dates were found on any official pricing or model page. Check each vendor's changelog or news page.
- The official Qwen (Alibaba Model Studio), Moonshot, Z.ai and MiniMax price pages were not fetched. Their prices above come from resellers.
- Mistral API prices and licences were not obtained.
- OpenRouter's very low input prices look unusual: GLM 5.3 at $0.0697 versus $1.26 on Together, and Kimi K3.1 Pro at $0.21 versus $2. They may be the cheapest provider or a promotion. Treat them as UNVERIFIED.

## Q2. Reasoning-token billing, prompt caching and batch discounts

### Takeaway
Every vendor bills reasoning or thinking tokens as output tokens. The Batch APIs from Anthropic, OpenAI and Google all cut prices by 50%. Caching saves a little on repeated task prompts in a repair loop, but output tokens dominate the cost.

### Cited Findings
- **Gemini:** for Gemini 4, "Every token the model processes is counted and billed, including thinking tokens." The pricing table marks thinking as billed as output for every text model. Source: [Gemini pricing](https://aistudio.google.com/docs/pricing).
- **OpenRouter:** "Reasoning tokens are considered output tokens and charged accordingly." If reasoning uses up the whole output budget, the response comes back empty or incomplete and is still billed. Source: [OpenRouter reasoning docs](https://openrouter.ai/docs/use-cases/reasoning-tokens).
- **Anthropic Message Batches:** 50% off both input and output. It can be combined with caching. Fast mode is not available in batch. Source: [Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing).
- **Anthropic cache pricing:**
  - Cache writes cost 1.25x input for a 5-minute cache, or 2x for a 1-hour cache.
  - Cache reads cost 0.1x input on most models, 0.05x on Opus 5.5 and Sonnet 5.5, and 0.025x on Fable and Mythos 5.1 and 5.2.
  - Source: [Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing).
- **Anthropic free usage:** the API has no free tier, and new accounts get no free credits. The minimum credit purchase is $5. Max, Ultra and Team subscription plans include monthly API credits. Source: [Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing).
- **OpenAI:** Batch is 50% off Standard, and Flex equals Batch pricing on most models. The pricing page does not describe how reasoning tokens are billed. Source: [OpenAI API pricing](https://developers.openai.com/api/docs/pricing).
- **Gemini:** Batch is 50% of Standard, and Flex matches Batch for most text models. Source: [Gemini pricing](https://aistudio.google.com/docs/pricing).
- **DeepSeek:** the page lists no separate reasoning rate; billing is simply total input plus output tokens. The 50% off-peak discount works like a batch discount for timed runs. Source: [DeepSeek pricing](https://api-docs.deepseek.com/quick_start/pricing).

### Inferences
- Run all closed models through their native Batch APIs. This halves cost and puts no extra limit on how hard the models reason.
- Schedule DeepSeek runs off-peak.
- Batching a 3-round repair loop means submitting each round as its own batch after compiling the previous round's output. That makes a run take longer (up to 24 hours per round per vendor SLA, UNVERIFIED), but keeps the 50% discount.

### Gaps
- OpenAI's reasoning-token billing was not confirmed on its own pages. It is presumably billed as output, as on OpenRouter.
- xAI's batch discount and reasoning-token billing were not stated.

## Q3. OpenRouter and alternative providers

### Takeaway
OpenRouter adds no markup on model prices. It charges a 5.5% fee when you buy credits by card (minimum $0.80), or 5% by crypto. Bring-your-own-key (BYOK) is free up to $25k a month of list-price usage. OpenRouter offers a single reasoning setting for all models, but each provider maps it differently, so results are only roughly comparable.

### Cited Findings
- **OpenRouter fees** (source: [OpenRouter FAQ](https://openrouter.ai/docs/faq)):
  - "There is no markup on inference pricing."
  - Buying credits costs a 5.5% fee by card ($0.80 minimum) or 5% by crypto.
  - BYOK is free up to $25,000 a month of list-price usage; above that, the fee is 5%.
- **OpenRouter free-model limits:** 50 requests a day with fewer than 10 credits, or 1,000 a day with at least 10 credits. Source: [OpenRouter FAQ](https://openrouter.ai/docs/faq).
- **OpenRouter's single `reasoning` setting** (source: [OpenRouter reasoning docs](https://openrouter.ai/docs/use-cases/reasoning-tokens)):
  - You set either `effort` or `max_tokens`. Effort levels are max, xhigh, high, medium, low, minimal and none. Each level reserves a share of the output limit: about 95% for max and xhigh, 80% for high, 50% for medium, 20% for low and 10% for minimal.
  - OpenAI and Grok models accept effort levels. Gemini, Anthropic and some Qwen models accept a token budget.
  - Effort-only models convert a token budget into an effort level.
  - Some models make reasoning mandatory and reject `none`. The `supported_efforts` field on `/api/v1/models` shows each model's options.
  - The docs do not mention DeepSeek.
- **Alternative providers:** Together publishes open-weight serverless prices; see Q1. Its page has a Batch column with no values filled in, and lists no free credits. Source: [Together pricing](https://www.together.ai/pricing).

### Inferences
- **Recommended setup:** use native APIs with batch for Anthropic, OpenAI and Google, and OpenRouter (or Together) for the open-weight models. Record the actual upstream provider and the quantization it serves, which OpenRouter reports per provider. Open-weight quality can differ between hosts.
- "Uniform effort" is not the same compute across vendors. Report the native setting used for each model, for example `effort=high` or a thinking budget of 32k tokens.

### Gaps
- Fireworks, Groq and DeepInfra pricing pages were not fetched.
- OpenRouter's rate limits for paid models were not quantified; the FAQ defers to its rate-limit docs.

## Q4. Running open-weight models locally

### Takeaway
Results from quantized models must be disclosed. The evidence is mixed: 4-bit quantization often matches full precision on coding benchmarks, but one well-known Aider result dropped from 71.4% to 53.4%.

### Cited Findings
- Qwen2.5-Coder-32B scored 71.4% on Aider's benchmark with the original BF16 weights and the same with Ollama's FP16 build. Ollama's q4_K_M build scored 53.4%. Source: [Simon Willison, "Quantization matters"](https://simonwillison.net/2024/Nov/23/quantization-matters/).
- A 2026 study found that quantization's effect on correctness is mostly statistically significant on harder tasks (BigCodeBench-Python). Source: [Quantize with Confidence? (arXiv 2607.14181)](https://arxiv.org/pdf/2607.14181).
- A study of coding agents found no significant accuracy loss after correcting for multiple comparisons, though Qwen-32B showed a consistent small drop. Source: [Beyond Accuracy: How Quantization Affects Coding Agents (arXiv 2611.02368)](https://arxiv.org/pdf/2611.02368). This was summarized from search results and the full paper was not read.
- Low-resource-language code study: in low-resource programming languages, small models at FP16 performed about as well as their 2-bit quantized versions and considerably worse than larger 4-bit models. Source: [arXiv 2410.14766](https://arxiv.org/pdf/2410.14766).

### Inferences
- These hardware figures are rule-of-thumb arithmetic and were not checked against a source. Weights need about 0.5 to 0.6 bytes per parameter at 4-bit, plus KV cache:
  - 7B to 9B at 4-bit: about 6 GB, fits an 8 to 12 GB GPU.
  - 32B to 35B at 4-bit: about 20 GB, fits a 24 GB GPU.
  - 70B at 4-bit: about 40 GB, needs 48 GB or more (2 x 24 GB, or a 64 GB+ unified-memory Mac).
  - Today's leading open-weight coders (DeepSeek V4, Kimi K3, GLM 5) are very large mixture-of-experts models. They are not practical locally, so use hosted APIs.
- For the leaderboard, give local models their own track labelled with runtime and quantization (for example "Ollama q4_K_M"). Prefer vLLM with BF16 or FP8 weights when comparing against hosted models.

### Gaps
- No current (2026) vendor hardware-requirement tables were fetched for Ollama, vLLM or llama.cpp.

## Q5. Token usage per task and a worked cost estimate

### Takeaway
Aider's polyglot benchmark (225 tasks across 6 languages including Rust, each with 2 attempts and test feedback) gives per-task figures. Input is about 10k to 15k tokens per task. Output is about 1.6k to 1.9k for non-reasoning models, about 6.5k at medium reasoning, and about 11k to 21k at high reasoning. A 19-model, 200-task × 3-run budget at high reasoning comes to about $2.4k at list prices, or about $1.4k with batch pricing. A 30% contingency is recommended.

### Cited Findings
Aider polyglot raw data, 225 test cases per run. Source: [Aider polyglot_leaderboard.yml](https://raw.githubusercontent.com/Aider-AI/aider/main/aider/website/_data/polyglot_leaderboard.yml).

| Model (setting) | Prompt tokens | Completion tokens | Total cost |
|---|---|---|---|
| gpt-5 (high) | 2,675,561 | 2,623,429 | $29.08 |
| gpt-5 (medium) | 2,827,261 | 1,468,799 | $17.69 |
| gemini-2.5-pro (32k thinking) | 2,719,961 | 4,648,227 | $49.88 |
| grok-4 (high) | 2,815,347 | 3,411,480 | $59.62 |
| DeepSeek-V3.2-Exp (Reasoner) | 2,191,446 | 1,645,129 | $1.30 |
| claude-opus-4 (32k thinking) | 2,567,514 | 363,142 | $65.75 |
| claude-sonnet-4 (no thinking) | 3,460,663 | 433,373 | $15.82 |
| Kimi K2 | 2,355,141 | 363,846 | $1.24 |

- The Aider leaderboard was last updated November 20, 2025, so it is stale for December 2026 models. Source: [Aider leaderboards](https://aider.chat/docs/leaderboards/).
- **Artificial Analysis:**
  - "Cost to run" is calculated from token prices × tokens used, with cache, reasoning and answer tokens priced separately.
  - One talk said o3 cost almost $2,000 to run their index.
  - No current December 2026 figures were retrieved.
  - Source: [Artificial Analysis methodology](https://artificialanalysis.ai/methodology).

### Inferences: worked estimate
**Assumptions per task-run** (my estimate; Rust compiler errors are verbose, and only failed tasks get repair rounds):
- **Non-reasoning:** 15k input, 2.5k output.
- **Medium reasoning:** 15k input, 9k output.
- **High reasoning:** 15k input, 16k output.
- These scale Aider's 2-attempt per-task figures (about 12k input; 1.6k to 20k output) by about 1.3x for a 3-round compiler-feedback loop.

**Volume:** 200 tasks × 3 runs = 600 task-runs per model. At high reasoning that is 9M input and 9.6M output tokens per model.

| Model | Price (in / out) | List cost at high reasoning | Batch / off-peak |
|---|---|---|---|
| Claude Fable 5.2 | $8 / $40 | $456 | $228 |
| gpt-6.3-astra | $8 / $40 | $456 | $228 |
| Claude Opus 5.5 | $4 / $20 | $228 | $114 |
| gemini-4-carbon | $4 / $20 | $228 | $114 |
| gemini-4-neon | $3 / $15 | $171 | $86 |
| gpt-5.3-codex | $1.75 / $14 | $150 | n/a |
| Claude Sonnet 5.5 | $2 / $10 | $114 | $57 |
| gpt-6.2-sol | $2 / $10 | $114 | $57 |
| Kimi K3.1 Pro (Together) | $2 / $10 | $114 | n/a |
| Kimi K3.1 Pro (OpenRouter, UNVERIFIED) | $0.21 / $8.10 | $80 | n/a |
| grok-4.7 | $2 / $6 | $76 | n/a |
| gpt-6.1-terra | $1 / $5 | $57 | $29 |
| Qwen4 Max (Together) | $1.50 / $4.50 | $57 | n/a |
| deepseek-v4-pro | $1.32 / $3.96 peak | $50 | $25 off-peak |
| GLM-5.3 (Together) | $1.26 / $3.96 | $49 | n/a |
| gemini-3.8-flash (2026 price) | $0.75 / $3.75 | $43 | $21 |
| deepseek-flash | $0.30 / $1.20 peak | $14 | $7 off-peak |
| MiniMax M3.1 Flash (Together) | $0.15 / $0.60 | $7 | n/a |
| Claude Haiku 5.5 | $0.10 / $0.50 | $6 | $3 |
| gpt-6-luna | $0.10 / $0.50 | $6 | $3 |

The Kimi K3.1 Pro rows are two alternative providers. Only one is counted in the totals below.

- **Totals for the 19 models (Kimi via OpenRouter):**
  - List prices: about $2,360.
  - With batch pricing on Anthropic, OpenAI and Google (and DeepSeek off-peak): about $1,400.
  - Leaving out the two $8 / $40 models: about $1,450 at list prices, or about $950 with batch.
  - Add 30% contingency for re-runs and debugging: about $1,800 to $3,100.
- **Formula:** cost per model = runs × tasks × (in_tok × in_price + out_tok × out_price) / 1e6.
- **Sensitivity:**
  - Claude 4.7 and later models tokenize about 30% more, so add about 30% to their rows.
  - Prompt caching across repair rounds saves only a few percent, because output dominates.
  - At medium reasoning, the high-reasoning figures fall by about 40%.

### Gaps
- No December 2026 per-task token counts were found for current models. 2026 frontier models may produce more reasoning tokens than 2025 models did. Run a 10-task pilot per model to measure before committing to the budget.
- No published Rust-specific token statistics were found.

## Q6. Free credits and how volunteer leaderboards fund runs

### Takeaway
Two credit programs were confirmed: OpenAI Researcher Access (up to $1,000) and Anthropic AI for Science (up to $20k, later up to $50k per project, aimed at science and biology). Neither is an obvious fit for a coding benchmark, but both accept applications. No sources were found on how other leaderboards fund their runs.

### Cited Findings
- **OpenAI Researcher Access Program:**
  - Up to $1,000 in API credits, valid for 12 months and not renewable.
  - Focus is responsible deployment, risk and societal impact.
  - The latest status notice found is a reopening on 2/3/2025.
  - Sources: [OpenAI RAP FAQ](https://help.openai.com/en/articles/10139500-researcher-access-program-faq), [application form](https://openai.com/form/researcher-access-program).
- **Anthropic AI for Science:**
  - Up to $20,000 in API credits over 6 months, with a focus on biology and life sciences.
  - A later post offers up to $50,000 per project; the date of that post was not confirmed.
  - The 2025 materials restrict it to academic and nonprofit researchers, which conflicts with the later post.
  - Sources: [Anthropic AI for Science](https://www.anthropic.com/news/ai-for-science-program), [Help Center](https://support.claude.com/en/articles/11199177-anthropic-s-ai-for-science-program), [Expanding support](https://anthropic.com/news/expanding-support-for-scientists).
- **Other Anthropic routes:** the pricing page says "Academic and research discounts might be available." Max, Ultra and Team plans include monthly API credits. Source: [Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing).
- **Google:** the free tier covers gemini-4-hydrogen, 3.8-flash, 3.5-flash-lite and others, but not Gemini 4 Carbon or Neon or 3.1 Pro. Free-tier data is used to improve Google products. The Contributor Tier (50% off) is invite-only. Source: [Gemini pricing](https://aistudio.google.com/docs/pricing).
- **Together:** no free credits are listed. Source: [Together pricing](https://www.together.ai/pricing).
- **xAI:** no free-credit program is mentioned. Source: [Grok models](https://docs.grok.com/docs/models).
- **Aider:** the page does not say who pays for runs. Source: [Aider leaderboards](https://aider.chat/docs/leaderboards/).

### Inferences
- **Practical approach:**
  - Run cheap models on Google's free tier, where data sharing is acceptable for a public benchmark.
  - Apply to the OpenAI Researcher Access Program and Anthropic programs.
  - Contact vendor developer-relations teams. Labs often provide credits or early access to public leaderboards, but this is UNVERIFIED.
  - Use GitHub Sponsors or Open Collective for donations.

### Gaps
- The following could not be verified in this pass:
  - OpenRouter, Fireworks, Groq or DeepInfra credit programs.
  - AWS, Azure or GCP research credit programs.
  - GitHub sponsorship for benchmarks.
  - How LiveBench, DevQualityEval or Aider fund their runs.
