# SDKWork Models SDK Workspace

`sdkwork-models-sdk` is the provider-standard file catalog SDK workspace for SDKWork.

It is not an OpenAPI-generated HTTP SDK family. It owns cross-language catalog loading, validation,
and query behavior over versioned JSON catalog artifacts in the repository root `models/`,
`sources/`, and `releases/` directories.

## Scope

This workspace owns:

- `loadCatalog`, `loadBundledCatalog`, and `loadVendorCatalog`
- `validateCatalog` and catalog query helpers
- decimal-safe pricing contracts and catalog key semantics
- language workspaces under `sdkwork-models-sdk-<language>/`

This workspace does not own:

- HTTP `*-api` route crates or OpenAPI authorities
- application databases or migration lifecycle
- provider routing overlays (see `overlays/` at repository root)
- RPC catalog services

## Public Packages

| Language | Workspace | Public package |
| --- | --- | --- |
| TypeScript | `sdkwork-models-sdk-typescript` | `@sdkwork/models` |
| Python | `sdkwork-models-sdk-python` | `sdkwork-models` |
| Java | `sdkwork-models-sdk-java` | `com.sdkwork.models:sdkwork-models` |
| Rust | `sdkwork-models-sdk-rust` | `sdkwork-models` |
| Flutter | `sdkwork-models-sdk-flutter` | `sdkwork_models` |

## Catalog Root

Set `SDKWORK_MODELS_CATALOG_ROOT` to this repository root when loading from a local checkout.
When unset, SDKs fall back to the CloudRouter submodule mount `data/sdkwork-models`.

## Verification

```powershell
pnpm --filter @sdkwork/models run test
cargo test --manifest-path sdks/sdkwork-models-sdk/sdkwork-models-sdk-rust/Cargo.toml
```

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=2d303edf49230959093d7a148b5180b63b4d6ef0fa753ea259307957863051e7 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Models Catalog SDK |
| SDK family | `sdkwork-models-sdk` |
| SDK owner | `sdkwork-models` |
| API authority | `sdkwork-models-api` |
| Surface | `open-api` |
| API prefix | `-` |
| Protocol | `http-openapi` |
| Auth | not declared in OpenAPI contract (see generated package README) |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

No HTTP operations are declared in this family's OpenAPI contract (RPC or manual-provider SDK). See the generated language READMEs and dependency SDKs for the callable surface.

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/models-sdk` | `npm install @sdkwork/models-sdk` | `sdkwork-models-sdk-typescript` | materialized |
| Python | `sdkwork-models` | `pip install sdkwork-models` | `sdkwork-models-sdk-python` | materialized |
| Java | `com.sdkwork.models:sdkwork-models` | `mvn dependency:get -Dartifact=com.sdkwork.models:sdkwork-models:LATEST` | `sdkwork-models-sdk-java` | materialized |
| Rust | `sdkwork-models` | `cargo add sdkwork-models` | `sdkwork-models-sdk-rust` | materialized |
| Flutter | `sdkwork_models` | `flutter pub add sdkwork_models` | `sdkwork-models-sdk-flutter` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [models-sdk-integration/SKILL.md](skills/models-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
