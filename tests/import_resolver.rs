//! Tests for `gltf::import_from_resolver` and `gltf::import_resources_with_resolver`.

use std::cell::RefCell;
use std::collections::HashMap;

use gltf::{import_from_resolver, UriResolver};

/// A 1x1 RGBA PNG, 70 bytes.
const PNG_1X1: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 252, 207, 192, 80, 15, 0, 4,
    133, 1, 128, 132, 169, 140, 33, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

/// A resolver that serves bytes from a map and records every call.
struct MemoryResolver {
    files: HashMap<String, Vec<u8>>,
    calls: RefCell<Vec<(String, String)>>,
}

impl MemoryResolver {
    fn new(files: &[(&str, &[u8])]) -> Self {
        Self {
            files: files
                .iter()
                .map(|(path, bytes)| ((*path).to_string(), bytes.to_vec()))
                .collect(),
            calls: RefCell::new(Vec::new()),
        }
    }

    fn calls(&self) -> Vec<(String, String)> {
        self.calls.borrow().clone()
    }
}

impl UriResolver for MemoryResolver {
    fn resolve(&self, document: &str, uri: &str) -> gltf::Result<Vec<u8>> {
        self.calls
            .borrow_mut()
            .push((document.to_string(), uri.to_string()));
        if let Some(bytes) = gltf::decode_data_uri(uri) {
            return bytes;
        }
        match self.files.get(uri) {
            Some(bytes) => Ok(bytes.clone()),
            None => Err(gltf::Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                uri.to_string(),
            ))),
        }
    }
}

#[test]
fn imports_external_buffer_through_resolver() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "model.bin", "byteLength": 4 } ]
    }"#;
    let resolver = MemoryResolver::new(&[
        ("model.gltf", json.as_bytes()),
        ("model.bin", &[1, 2, 3, 4]),
    ]);

    let (document, buffers, images) =
        import_from_resolver(&resolver, "model.gltf").expect("import should succeed");

    assert_eq!(document.buffers().len(), 1);
    assert_eq!(buffers.len(), 1);
    assert_eq!(buffers[0].0, vec![1, 2, 3, 4]);
    assert!(images.is_empty());
    assert_eq!(
        resolver.calls(),
        vec![
            ("".to_string(), "model.gltf".to_string()),
            ("model.gltf".to_string(), "model.bin".to_string()),
        ]
    );
}

#[test]
fn pads_buffer_to_four_byte_multiple() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "model.bin", "byteLength": 3 } ]
    }"#;
    let resolver =
        MemoryResolver::new(&[("model.gltf", json.as_bytes()), ("model.bin", &[1, 2, 3])]);

    let (_, buffers, _) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(buffers[0].0, vec![1, 2, 3, 0]);
}

#[test]
fn rejects_buffer_shorter_than_declared_length() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "model.bin", "byteLength": 8 } ]
    }"#;
    let resolver =
        MemoryResolver::new(&[("model.gltf", json.as_bytes()), ("model.bin", &[1, 2, 3])]);

    let error = import_from_resolver(&resolver, "model.gltf").unwrap_err();

    match error {
        gltf::Error::BufferLength {
            buffer,
            expected,
            actual,
        } => {
            assert_eq!(buffer, 0);
            assert_eq!(expected, 8);
            assert_eq!(actual, 4);
        }
        other => panic!("unexpected error: {:?}", other),
    }
}

#[test]
fn imports_image_from_buffer_view() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "model.bin", "byteLength": 70 } ],
        "bufferViews": [ { "buffer": 0, "byteOffset": 0, "byteLength": 70 } ],
        "images": [ { "bufferView": 0, "mimeType": "image/png" } ]
    }"#;
    let resolver = MemoryResolver::new(&[("model.gltf", json.as_bytes()), ("model.bin", PNG_1X1)]);

    let (_, _, images) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(images.len(), 1);
    assert_eq!(images[0].width, 1);
    assert_eq!(images[0].height, 1);
    assert_eq!(images[0].format, gltf::image::Format::R8G8B8A8);
    assert_eq!(images[0].pixels.len(), 4);
    assert_eq!(
        resolver.calls(),
        vec![
            ("".to_string(), "model.gltf".to_string()),
            ("model.gltf".to_string(), "model.bin".to_string()),
        ]
    );
}

#[test]
fn bin_buffer_comes_from_the_blob() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "byteLength": 4 } ]
    }"#;
    let document = gltf::Gltf::from_slice(json.as_bytes()).unwrap().document;
    let resolver = MemoryResolver::new(&[]);

    let (buffers, images) = gltf::import_resources_with_resolver(
        &document,
        "model.gltf",
        Some(vec![1, 2, 3, 4]),
        &resolver,
    )
    .unwrap();

    assert_eq!(buffers[0].0, vec![1, 2, 3, 4]);
    assert!(images.is_empty());
    assert!(resolver.calls().is_empty());
}

#[test]
fn bin_buffer_without_blob_is_rejected() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "byteLength": 4 } ]
    }"#;
    let document = gltf::Gltf::from_slice(json.as_bytes()).unwrap().document;
    let resolver = MemoryResolver::new(&[]);

    let error =
        gltf::import_resources_with_resolver(&document, "model.gltf", None, &resolver).unwrap_err();

    assert!(matches!(error, gltf::Error::MissingBlob));
}

#[test]
fn imports_image_from_relative_uri() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "images": [ { "uri": "albedo.png", "mimeType": "image/png" } ]
    }"#;
    let resolver = MemoryResolver::new(&[("model.gltf", json.as_bytes()), ("albedo.png", PNG_1X1)]);

    let (_, _, images) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(images.len(), 1);
    assert_eq!(images[0].width, 1);
    assert_eq!(
        resolver.calls(),
        vec![
            ("".to_string(), "model.gltf".to_string()),
            ("model.gltf".to_string(), "albedo.png".to_string()),
        ]
    );
}

#[test]
fn decode_data_uri_decodes_base64_payload() {
    let bytes = gltf::decode_data_uri("data:application/octet-stream;base64,AQIDBA==")
        .expect("data URI should be recognized")
        .expect("payload should decode");

    assert_eq!(bytes, vec![1, 2, 3, 4]);
}

#[test]
fn decode_data_uri_ignores_a_relative_path() {
    assert!(gltf::decode_data_uri("model.bin").is_none());
}

#[test]
fn imports_image_from_data_uri() {
    let base64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    let json = format!(
        r#"{{
            "asset": {{ "version": "2.0" }},
            "images": [ {{ "uri": "data:image/png;base64,{}" }} ]
        }}"#,
        base64
    );
    let resolver = MemoryResolver::new(&[("model.gltf", json.as_bytes())]);

    let (_, _, images) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(images.len(), 1);
    assert_eq!(images[0].width, 1);
    assert_eq!(
        resolver.calls(),
        vec![
            ("".to_string(), "model.gltf".to_string()),
            (
                "model.gltf".to_string(),
                format!("data:image/png;base64,{}", base64)
            ),
        ]
    );
}

#[test]
fn resolver_error_maps_to_io() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "missing.bin", "byteLength": 4 } ]
    }"#;
    let resolver = MemoryResolver::new(&[("model.gltf", json.as_bytes())]);

    let error = import_from_resolver(&resolver, "model.gltf").unwrap_err();

    match error {
        gltf::Error::Io(error) => assert_eq!(error.kind(), std::io::ErrorKind::NotFound),
        other => panic!("unexpected error: {:?}", other),
    }
}

#[test]
fn two_images_with_one_uri_cause_two_calls() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "images": [
            { "uri": "albedo.png", "mimeType": "image/png" },
            { "uri": "albedo.png", "mimeType": "image/png" }
        ]
    }"#;
    let resolver = MemoryResolver::new(&[("model.gltf", json.as_bytes()), ("albedo.png", PNG_1X1)]);

    let (_, _, images) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(images.len(), 2);
    let calls = resolver.calls();
    let albedo_calls = calls.iter().filter(|(_, uri)| uri == "albedo.png").count();
    assert_eq!(albedo_calls, 2);
}

#[test]
fn closure_is_a_resolver() {
    let json = r#"{
        "asset": { "version": "2.0" },
        "buffers": [ { "uri": "model.bin", "byteLength": 4 } ]
    }"#;
    let resolver = |_document: &str, uri: &str| -> gltf::Result<Vec<u8>> {
        match uri {
            "model.gltf" => Ok(json.as_bytes().to_vec()),
            "model.bin" => Ok(vec![1, 2, 3, 4]),
            other => Err(gltf::Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                other.to_string(),
            ))),
        }
    };

    let (_, buffers, _) = import_from_resolver(&resolver, "model.gltf").unwrap();

    assert_eq!(buffers[0].0, vec![1, 2, 3, 4]);
}
