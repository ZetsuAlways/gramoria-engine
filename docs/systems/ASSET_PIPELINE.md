# Asset Pipeline

**Status:** Design outline; implementation not started.

## 1. Purpose

The asset pipeline converts source assets into data that the engine can validate and load at runtime. The first goal is to prove a small end-to-end path with common formats before introducing a proprietary cooked format.

## 2. Initial source formats

The current architecture proposes:

- **Models and scenes:** glTF 2.0 / GLB.
- **Textures:** PNG.
- **Audio test assets:** WAV.
- **Shaders:** GLSL source compiled to SPIR-V for Vulkan.

These are initial candidates recorded in the architecture baseline. Runtime compression, streaming, and production asset formats remain open decisions.

## 3. Responsibilities

The pipeline is expected to separate:

- Source assets authored or obtained by the project.
- Validation and conversion performed by development tools.
- Cooked/runtime-ready assets consumed by the engine.
- Runtime loading, resource creation, and lifetime management.

The Rust engine owns runtime asset loading and integration with renderer/scene resources. The planned `assetc` tool is a standalone C++ command-line program built with CMake; it is not part of the per-frame runtime.

## 4. First vertical path

The first asset milestone should remain deliberately small:

1. Select one test GLB and its referenced texture assets.
2. Validate that the file can be parsed and its required data is understood.
3. Load the model and textures through the runtime path.
4. Create the corresponding renderer resources.
5. Render the asset in a deterministic test scene.
6. Record supported features and limitations.

Do not design a proprietary asset format before this source-format path works.

## 5. Planned asset compiler

The initial `assetc` scope is a standalone tool for validation and deterministic packaging. Its command-line interface, output format, dependency list, and CMake project are not yet specified.

Any future cooked format must define at least:

- Format version and compatibility policy.
- Endianness and numeric representation.
- Alignment and binary layout.
- Bounds and validation rules.
- Error reporting for malformed or unsupported input.
- Deterministic output expectations.

## 6. Dependency policy

Potential libraries such as `gltf` and `image` are candidates for evaluation at the asset milestone, not current dependencies. Review purpose, alternatives, license, platform/build implications, and maintenance before adoption.

## 7. Testing

Planned tests include:

- Valid and invalid asset metadata.
- Missing or malformed referenced files.
- Unsupported glTF features.
- Texture decoding and dimensions.
- Deterministic tool output, if packaging is implemented.
- Runtime load failures and resource cleanup.

The exact supported glTF feature subset must be documented when the importer is implemented.
