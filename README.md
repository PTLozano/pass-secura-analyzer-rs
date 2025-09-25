# password-validation-rs

A small Rust service/library that validates password strength and structural constraints via a layered (basic + complexity) rule set exposed through an HTTP endpoint using `axum`.

The core goals:
- Provide a composable validation pipeline (Chain of Responsibility style) for password policies.
- Offer a default configuration with sane constraints (length, blacklist, invalid chars, sequential char check).
- Allow per‑character–class "complexities" (lowercase, uppercase, numbers, special characters) with their own constraints.

> NOTE: Error messages are currently written in Portuguese.

---

## Table of Contents
1. Features
2. Quick Start
3. HTTP API
4. Data Structures
5. Validation Flow
6. Default Configuration
7. Complexity Model
8. Error Messages
9. Logging
10. Security Considerations
11. Project Structure
12. Design & Patterns
13. Extending / Customizing
14. Known Limitations / Potential Improvements
15. Development Scripts / Commands
16. License

---

## 1. Features

- Password validation endpoint: `POST /api/password/validate`
- Basic rules:
  - Minimum length
  - Optional maximum length
  - Forbidden characters
  - Blacklist check
  - Sequential character detection
- Complexity rules (per character class):
  - Minimum length (of characters belonging to that class)
  - Optional maximum length
  - Minimum repeated occurrence of any single character (see caveat below)
  - Maximum repeated occurrence of any single character
- Secure password handling via `secure-types::SecureString` (prevents accidental exposure in logs by design).
- Async runtime powered by `tokio`.
- Structured logging with `log` + `tracing-subscriber`.
- Extensible handler chain for custom complexity validations.

---

## 2. Quick Start

Prerequisites:
- Rust (with support for edition 2024 toolchain)
- Cargo

Run the service:
```bash
cargo run
```

By default it binds to:
```
http://0.0.0.0:8080
```

Override the port:
```bash
PORT=5002 cargo run
```

Run tests:
```bash
cargo test
```

(Currently there are a few unit tests; more can be added as you extend logic.)

---

## 3. HTTP API

### Endpoint
`POST /api/password/validate`

### Request Body (JSON)
```json
{
  "password": "MyS3cure!Pass"
}
```
The `password` field is deserialized into a `SecureString`.

### Successful Response
```json
{
  "isValid": true
}
```

### Error Response
```json
{
  "isValid": false,
  "message": "A senha deve conter no mínimo 8 caracter(es)"
}
```

HTTP Status Codes:
- `200 OK` when password passes all validations
- `400 Bad Request` when any rule fails

---

## 4. Data Structures

### Request DTO
```rust
pub struct PasswordValidationRequest {
    pub password: SecureString,
}
```

### Response DTO
```rust
pub struct PasswordValidationResponse {
    is_valid: bool,
    message: Option<String>,
}
```

### Core Config Structures
`Config` defines global rules plus optional per‑complexity rules:
```rust
pub struct Config {
    pub minimum_length: u16,
    pub maximum_length: Option<u16>,
    pub invalid_char: Option<String>,
    pub max_sequence_chars: Option<u8>,
    pub black_list_passwords: Option<Vec<String>>,
    pub complexities: Option<Vec<Complexity>>,
}
```

`Complexity` targets a character class:
```rust
pub struct Complexity {
    pub enabled: bool,
    pub minimum_length: Option<u16>,
    pub maximum_length: Option<u16>,
    pub minimum_repeat_char_count: Option<u16>,
    pub maximum_repeat_char_count: Option<u16>,
    pub complexity_type: ComplexityType,
    pub identifier: String,
}
```

Character classes:
```rust
pub enum ComplexityType {
    Lowercase(String),
    Uppercase(String),
    Number(String),
    SpecialChar(String),
}
```

---

## 5. Validation Flow

1. Basic validations (`basic_validations`):
   - Minimum length
   - Maximum length (if configured)
   - Invalid character presence
   - Blacklist membership
   - Sequential character constraint

2. Complexity validations (`custom_validations`):
   - For each enabled `Complexity`, a handler chain is dynamically constructed.
   - Each handler enforces one of:
     - Minimum length of that class
     - Maximum length of that class
     - Minimum repeated character count (see limitation)
     - Maximum repeated character count

3. Short-circuit behavior:
   - First failing rule returns an error (no aggregation of multiple issues).

4. Response mapping:
   - `Ok(())` => `isValid: true`
   - `Err(e)` => `isValid: false`, `message: e.to_string()`

---

## 6. Default Configuration

From `impl Default for Config`:

```text
minimum_length: 8
maximum_length: Some(64)
invalid_char: Some("`'\"|=")
max_sequence_chars: Some(3)
black_list_passwords: ["password", "123456", "qwerty"]
complexities:
  - Lowercase letters:
      minimum_length: 2
  - Uppercase letters:
      minimum_length: 2
  - Numbers:
      minimum_length: 2
  - Special characters:
      minimum_length: 2
      set: !@#$%^&*()-_+[{]}\;:,<.>/?~
```

Meaning:
- Password must be ≥ 8 chars and ≤ 64 (unless changed)
- Cannot contain the invalid characters: `` ` ' " | = ``
- Cannot contain a sequence of 3 ascending characters (e.g. `abc`, `123`, `%&'`)
- Must contain at least 2 lowercase, 2 uppercase, 2 digits, 2 special chars

---

## 7. Complexity Model Details

For each `Complexity`:
- The character *alphabet* is the string inside `ComplexityType::*`.
- Only those characters are counted for min/max length checks.
- Repetition logic:
  - A map of counts per character of that class is built.
  - `maximum_repeat_char_count` and `minimum_repeat_char_count` compare against the highest single-character repetition (not total in class).
    - Example: If lowercase complexity requires `minimum_repeat_char_count = 2` and password has only one `a` but one `b`, the maximum repetition is 1 ⇒ fails.
    - This is atypical vs. standard "at least N lowercase letters" rules (already enforced separately via `minimum_length`). Consider refining if needed.

Handler chain creation (order: minimum length, maximum length, minimum repeated, maximum repeated) is defined in code. Currently there is a known issue (see Limitations) with setting of the maximum repeated handler condition.

---

## 8. Error Messages (Portuguese Samples)

| Error Variant | Message |
| ------------- | ------- |
| BlackList | A senha não pode ser utilizada por estar na lista de senhas proibídas |
| SequentialChar | A senha não pode conter caracteres sequenciais como "123", "abc" ou especiais como "#$%" |
| InvalidChar(x) | A senha não pode conter um ou mais dos seguintes caracteres "x" |
| MaximumCharLength(n) | A senha deve conter no máximo n caracter(es) |
| MinimumCharLength(n) | A senha deve conter no mínimo n caracter(es) |
| ComplexityMaximumCharLength(id, n) | A senha deve conter no máximo n caracter(es) para id |
| ComplexityMinimumCharLength(id, n) | A senha deve conter no mínimo n caracter(es) para id |
| ComplexityMaximumRepeatedCharLength(id, n) | Quantidade máxima de caracteres iguais é de n para id |
| ComplexityMinimumRepeatedCharLength(id, n) | Quantidade mínima de caracteres iguais é de n para id |

---

## 9. Logging

Uses:
- `log` crate API
- `tracing-subscriber` for initialization in `main`

Log levels used:
- `info!` for server start and validation results
- `warn!` when a complexity is not enabled but queried
- `trace!` for default port fallback

You can change verbosity by setting:
```bash
RUST_LOG=info cargo run
```
or:
```bash
RUST_LOG=debug cargo run
```

---

## 10. Security Considerations

- `SecureString` helps prevent accidental exposure; still ensure:
  - No debug formatting of request bodies in production logs.
  - HTTPS termination via reverse proxy (not handled here).
  - Rate limiting / brute-force mitigation is NOT implemented.
  - Blacklist is static in memory; consider dynamic loading or hashing.
- Sequential detection logic is simplistic (only ascending ASCII sequences).
- No timing resistance for comparisons (not usually needed for structural validation, but be aware).

---

## 11. Project Structure

```
src/
  main.rs                # App bootstrap & HTTP server
  application/
    handlers/
      routes/            # HTTP route handlers (password endpoint)
      chains/            # Chain handlers for complexity validations
        common/          # Basic primitive validators
    services/            # Validation orchestration logic
  domain/
    dtos/                # Request / response objects
    enums.rs             # ValidationError enum & Display impl
    models/              # Config, Settings, Complexity
```

---

## 12. Design & Patterns

- Chain of Responsibility:
  - Each complexity builds a linked chain of handlers (`Handler` trait) that can validate one concern and pass along to the next.
- Separation of Concerns:
  - `application` layer orchestrates interactions and service logic.
  - `domain` holds pure data structures and enums.
- DTO vs Config:
  - DTOs are external-facing (request/response).
  - `Config` and `Complexity` are internal policy definitions.
- Extensibility:
  - Add new complexity types or handlers without changing existing ones' logic.
  - Add more basic validation steps before complexity evaluation.

---

## 13. Extending / Customizing

1. Change Default Policy:
   - Edit `impl Default for Config` in `src/domain/models/config.rs`.

2. Add New Complexity Type:
   - Extend `ComplexityType` enum.
   - Adjust `process_chars` to handle the new variant.

3. Add a New Rule (e.g., entropy score):
   - Introduce a new handler implementing `Handler`.
   - Register it in `get_validator_handlers`.

4. Externalize Configuration:
   - Currently hardcoded.
   - You could:
     - Load JSON from file / env
     - Deserialize into `Config`
     - Inject into `validate_password`.

5. Aggregate Errors:
   - Right now first failure ends validation.
   - To aggregate:
     - Change return types to collect `Vec<ValidationError>`.

---

## 14. Known Limitations / Potential Improvements

| Area | Detail / Suggestion |
|------|----------------------|
| Handler assembly bug | In `get_validator_handlers`, `ValidateMaximumRepeatedCharHandler` is appended only if `minimum_repeat_char_count.is_some()` (likely should check `maximum_repeat_char_count`). |
| Sequential logic | Fails when a run is exactly equal to configured limit (e.g., limit=3, sequence of length 3). You may want `>=` instead of `==` or refine semantics. |
| Repetition semantics | Minimum/maximum repeated char logic inspects only the max count of any single character, not total per class. Might not match typical policies. |
| No config injection | All policies are static; no per-request override or external config file. |
| Localization | Only Portuguese messages; consider i18n strategy. |
| No structured error codes | Could add machine-readable codes alongside messages. |
| Missing tests | Expand unit and integration tests (HTTP tests with `axum::Router`). |
| Performance | Fine for small scale; for high throughput consider benchmarking. |
| Security hardening | No rate limiting / audit logging / metrics. |
| Lack of CI | Add GitHub Actions for lint + test + fmt. |

---

## 15. Development Commands

Format:
```bash
cargo fmt
```

Clippy (lint):
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Run:
```bash
cargo run
```

Test:
```bash
cargo test
```

---

## 16. License

MIT (see `Cargo.toml` metadata). Add a dedicated `LICENSE` file for clarity if distributing.

---

## Example cURL

```bash
curl -X POST http://localhost:8080/api/password/validate \
  -H "Content-Type: application/json" \
  -d '{"password":"Aa1!Bb2@"}'
```

Possible success:
```json
{ "isValid": true }
```

Failure (e.g., too short):
```json
{ "isValid": false, "message": "A senha deve conter no mínimo 8 caracter(es)" }
```

---

## Future Ideas

- Configurable JSON policy loading (`CONFIG_PATH`)
- Metrics (Prometheus exporter)
- OpenAPI spec generation
- WebAssembly build for client-side validation
- Error code enumeration (e.g., `PW_MIN_LEN`, `PW_BLACKLIST`, etc.)

---

## Contributing

1. Fork repository
2. Create feature branch
3. Add tests for new behavior
4. Open PR describing changes & rationale

---

If you need enhancements or would like a configuration loader / OpenAPI spec, feel free to request it. Happy coding!