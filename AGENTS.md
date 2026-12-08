# AGENTS.md

## Communication

Obey ASD-STE100 (Simplified Technical English) in all text that you write: chat replies, commit
messages, code comments, documentation, and this file.

- Write one instruction in one sentence.
- Use the imperative form for instructions.
- Use a maximum of 20 words in a procedural sentence and 25 words in a descriptive sentence.
- Use a maximum of 6 sentences in a paragraph.
- Use the active voice and the simple present tense.
- Write the articles "a", "an", and "the". Write "that" before a clause.
- Use one word for one meaning. Use the same word for the same meaning in all text.
- Use only words that are in the ASD-STE100 dictionary. If a word is not there, use a technical
  noun or a different approved word.
- Remove idioms, metaphor, contractions, and semicolons.
- Use a vertical list for a sequence of steps.

## Project

`gltf` is a glTF 2.0 loader. The workspace contains three crates: `gltf`, `gltf-json`, and
`gltf-derive`.

## Tests

`tests/import_sample_models.rs` imports all models in `glTF-Sample-Assets/Models/`. This directory
is not in the repository. Clone `KhronosGroup/glTF-Sample-Assets` into the repository root before
you run the tests.

Use one of these two commands:

- `cargo test --all --features allow_empty_texture,allow_empty_animation_target_node`
- `cargo test --all --all-features`

Do not use `cargo test` with the default features. The model `SheenWoodLeatherSofa` keeps its image
references in the extension `EXT_texture_webp`. The default features exclude this extension. Thus
the import reports `Error::Missing`, and the test fails.
