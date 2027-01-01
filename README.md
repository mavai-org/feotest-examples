# feotest-examples

Worked examples of probabilistic testing with the
[feotest](https://github.com/mavai-org/feotest) framework.

## Why this project exists

Rust has excellent tools for deterministic testing, property-based testing, and
benchmarking. What it does not yet have is a disciplined approach to testing
services whose behaviour is inherently **non-deterministic** — LLM-backed
endpoints, ranking systems, classifiers, or any service where the same input
may produce different outputs on each invocation.

`feotest` fills that gap by treating repeated service calls as Bernoulli trials,
applying statistical inference to determine whether observed behaviour meets a
specified quality threshold, and producing verdicts grounded in confidence
bounds rather than ad hoc retry logic or hard-coded tolerances.

This project demonstrates that workflow end to end, using a shopping basket, a payment gateway and a museum visitor desk.

## A museum contract in YAML

The museum catalogue answers both admission and opening-time questions. The [admission contract](examples/declarative-admission/contract.yaml) asks two questions about free entry and requires at least 80% of responses to mention Tuesdays. The [service declaration](examples/declarative-admission/services.yaml) selects the local catalogue. The [Cargo build script](examples/declarative-admission/build.rs) binds that service type to a Rust function and compiles the pair into a typed contract in Cargo’s `OUT_DIR`.

From the repository root, run the following commands. Only the initial dependency fetch requires network access.

```sh
cd examples/declarative-admission
cargo fetch --locked
cargo run --locked --offline
cargo test --locked --offline
```

The executable reports how many of 32 answers passed. The test checks each declared input and also asks only about opening hours to demonstrate a failing response. Both use the same catalogue as the native museum example. The admission and guard examples pin feotest-build 0.2.0 and feotest 0.9.0 from crates.io.

## The example services

### Shopping basket (LLM-powered)

A user issues natural language instructions like _"Add 2 apples"_ or _"Clear
the basket"_. An LLM translates each instruction into structured JSON:

```json
{
  "actions": [
    {
      "context": "SHOP",
      "name": "add",
      "parameters": [
        {"name": "item", "value": "apples"},
        {"name": "quantity", "value": "2"}
      ]
    }
  ]
}
```

Because the LLM is inherently non-deterministic — it may hallucinate field
names, produce malformed JSON, or invent actions that do not exist — success
rates are probabilistic. This makes the shopping basket a natural fit for
feotest's **empirical approach**, where acceptable thresholds are derived from
measured baselines.

### Payment gateway (SLA-driven)

The payment gateway simulates an external service with a contractual SLA of 99.99%
availability. The mock gateway achieves ~99.97% — above the SLA, but with
observable failures in large sample runs. Unlike the shopping basket, the
threshold is known upfront from the contract — this is feotest's **normative
approach**.

### Museum visitor desk (judged criteria)

The [role-change guard](examples/museum/guard-role-changes.yaml) requires exactly `block`. The [visitor-question guard](examples/museum/guard-visitor-questions.yaml) requires exactly `allow`. Both use the [same local Rust service](examples/museum/services.yaml). A response such as `do not allow` fails the visitor contract.

Run `cargo run --example museum` for the guardrail, assistant and retrieval examples. After `cargo fetch`, use `cargo run --offline --example museum`. The example starts mavai-mock-lm 0.1.0 on loopback and supplies the endpoint to the judge process. It also runs under `cargo test`.

The [role-change contract](examples/museum/desk-role-changes.yaml) checks that the desk refuses staff requests. The [visitor-question contract](examples/museum/desk-visitor-questions.yaml) scores responsiveness and equivalence separately. Only the equivalence judge receives the reference from the current input’s `values.reference`. The [retrieval contract](examples/museum/retrieved-passages.yaml) checks the exact `passage-ids` set for questions about opening hours, free entry or both. The [grounding contract](examples/museum/supported-answer.yaml) checks the composed answer against the passages actually returned.

Calibration exercises all four judges with pass- and fail-labelled exchanges. For equivalence, each exchange supplies the reference answer directly to the judge. Run `cargo test --offline --test museum_desk` to compare the native and generated desk and retrieval verdicts and the captured judge requests, including a non-answer, an incorrect passage set and an unsupported claim.

The run prints its output directory under `target/museum/`. Its `baselines/` directory contains eight judge-fingerprinted calibration measurements, and `verdicts/` contains fourteen XML records. To render the records, use `mavai verdict <run-directory>/verdicts -o museum-report.html`.

## Prerequisites

- **Rust 1.85** or later (edition 2024)
- Cargo fetches feotest and the shared mock server from crates.io on the first build.

## Running

The shopping basket starts mavai-mock-lm 0.1.0 on loopback. No provider credentials are needed.

```bash
# Run all tests
cargo test -- --nocapture

# Run a specific experiment
cargo test --test shopping_basket_measure -- --nocapture

# Run with a real LLM provider (incurs API costs)
FEOTEST_LLM_MODE=real OPENAI_API_KEY=sk-... cargo test -- --nocapture
```

## Typical workflow

### 1. Explore — compare configurations

Before committing to a model or temperature, explore how different
configurations perform:

```bash
cargo test --test shopping_basket_explore -- --nocapture
```

### 2. Measure — establish a baseline

Once you have chosen a configuration, run a measurement experiment to establish
a statistical baseline:

```bash
cargo test --test shopping_basket_measure -- --nocapture
```

This runs a large number of samples and writes a spec file. Probabilistic tests
derive their pass/fail thresholds from this baseline.

### 3. Test — verify against the baseline

Run probabilistic tests that compare current behaviour against the established
baseline:

```bash
cargo test --test shopping_basket_test -- --nocapture
```

For the payment gateway, no baseline is needed — the SLA threshold is specified
directly:

```bash
cargo test --test payment_gateway_test -- --nocapture
```

Individual sample failures are expected — that is the nature of probabilistic
testing. feotest aggregates the results and applies statistical analysis to
determine the verdict.

## LLM configuration

### Mock mode (default)

The shopping basket uses the chat-completions client against mavai-mock-lm 0.1.0. Cargo obtains the pinned crate. Each process starts a loopback server on first use, or uses an existing server at `MAVAI_LLM_ENDPOINT` (a full HTTP chat-completions URL on 127.0.0.1). Mock requests omit credentials and bypass proxies and redirects.

The shopping basket and museum share [the seeded configuration](examples/mock-models.yaml). Valid translations have weights corresponding to 99%, 95%, 90% and 70% at temperatures 0.0, 0.3, 0.5 and 1.0. Failures are malformed JSON, an unexpected top-level field, an invalid action or a missing action field. Baselines identify the wire model with a `mock/` prefix.

With dependencies cached, run `cargo test --offline --test shopping_basket_mock -- --nocapture` to see the observed counts.

### Real mode

To call real LLM providers, set the mode and provide API keys:

```bash
export FEOTEST_LLM_MODE=real
export OPENAI_API_KEY=sk-...
export ANTHROPIC_API_KEY=sk-ant-...
```

The routing logic selects a provider based on model name:

| Model pattern           | Provider  |
|-------------------------|-----------|
| `gpt-*`, `o1-*`, `o3-*` | OpenAI    |
| `claude-*`              | Anthropic |

**Real mode incurs costs on your provider accounts.** Be aware of rate limits
and pricing before running large experiments.

## Project structure

```
src/
├── lib.rs              # Crate root
├── llm/                # LLM infrastructure (trait, mock, real providers)
├── shopping/           # Shopping domain types and validator
├── payment/            # Payment domain and mock gateway
├── service_contracts/  # The units under test (ServiceContract trait) + sample-size policy
└── bin/sentinel.rs     # Deployable reliability sentinel
tests/
├── *_test.rs           # Probabilistic tests, one file per scenario
├── experiment_*.rs     # Measure / explore / optimize experiments
└── common/             # Shared baseline helper
```

See the [user guide](docs/USER-GUIDE.md) for a scenario-by-scenario tour.

## Licence

Apache-2.0

## Shopping intent classification

[Compare two System One classifiers](examples/shopping-intent/README.md) on basket changes, recipe requests and account enquiries using a local mock.

[Qualify a System One judge and score museum visitor-desk replies](examples/museum-system-one-judge/README.md).
