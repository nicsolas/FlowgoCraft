//! URL-safe shareable flowchart codec.
//!
//! Serializes a [`Program`] to Flowgorithm `.fprg` XML, compresses it into an
//! in-memory deflated ZIP archive, and encodes the result as unpadded RFC 4648
//! URL-safe Base64 (`A-Z`, `a-z`, `0-9`, `-`, `_`). Works identically on native
//! targets and `wasm32-unknown-unknown`.

use crate::model::Program;
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Public web app base URL used when constructing shareable links.
#[allow(dead_code)]
pub const SHARE_BASE_URL: &str = "https://nicsolas.github.io/FlowgoCraft/";

/// Maximum allowed decompressed XML payload size (2 MiB) to protect against zip bombs.
#[allow(dead_code)]
pub const MAX_DECOMPRESSED_BYTES: usize = 2 * 1024 * 1024;

/// Upper bound on encoded base64url input length accepted before decoding (4 MiB).
const MAX_ENCODED_BYTES: usize = 4 * 1024 * 1024;

const B64URL_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Encodes a [`Program`] into a compact, URL-safe base64url string containing
/// a deflated `.fprg` archive.
#[allow(dead_code)]
pub fn encode_share_payload(program: &Program) -> Result<String, String> {
    let xml = program.to_fprg_xml();
    if xml.len() > MAX_DECOMPRESSED_BYTES {
        return Err(format!(
            "Programma troppo grande per la condivisione ({} byte, limite {} byte).",
            xml.len(),
            MAX_DECOMPRESSED_BYTES
        ));
    }

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(9));
        writer
            .start_file("p.fprg", options)
            .map_err(|e| format!("Impossibile creare l'archivio di condivisione: {e}"))?;
        writer
            .write_all(xml.as_bytes())
            .map_err(|e| format!("Impossibile comprimere il diagramma: {e}"))?;
        writer
            .finish()
            .map_err(|e| format!("Impossibile finalizzare l'archivio di condivisione: {e}"))?;
    }

    Ok(base64url_encode(&cursor.into_inner()))
}

/// Decodes a base64url share payload back into a [`Program`], enforcing the
/// [`MAX_DECOMPRESSED_BYTES`] safety cap against zip bombs.
#[allow(dead_code)]
pub fn decode_share_payload(payload: &str) -> Result<Program, String> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Err("Payload di condivisione vuoto.".into());
    }
    if trimmed.len() > MAX_ENCODED_BYTES {
        return Err(format!(
            "Payload di condivisione troppo grande (limite {} byte).",
            MAX_ENCODED_BYTES
        ));
    }

    let compressed = base64url_decode(trimmed)?;
    let mut archive = ZipArchive::new(Cursor::new(compressed))
        .map_err(|e| format!("Payload di condivisione non valido (ZIP corrotto): {e}"))?;
    if archive.is_empty() {
        return Err("Archivio di condivisione vuoto.".into());
    }

    let fprg_name = archive
        .file_names()
        .find(|n| n.to_ascii_lowercase().ends_with(".fprg"))
        .map(str::to_string);

    let file = match fprg_name {
        Some(ref name) => archive
            .by_name(name)
            .map_err(|e| format!("Impossibile leggere '{name}' dall'archivio: {e}"))?,
        None => archive
            .by_index(0)
            .map_err(|e| format!("Impossibile leggere il diagramma dall'archivio: {e}"))?,
    };

    if file.size() > MAX_DECOMPRESSED_BYTES as u64 {
        return Err(format!(
            "Il diagramma decompresso supera il limite massimo di {} byte.",
            MAX_DECOMPRESSED_BYTES
        ));
    }

    let initial_cap = (file.size() as usize).min(MAX_DECOMPRESSED_BYTES);
    let mut buf = Vec::with_capacity(initial_cap);
    let mut limited = file.take((MAX_DECOMPRESSED_BYTES + 1) as u64);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("Errore durante la decompressione del diagramma: {e}"))?;

    if buf.len() > MAX_DECOMPRESSED_BYTES {
        return Err(format!(
            "Il diagramma decompresso supera il limite massimo di {} byte.",
            MAX_DECOMPRESSED_BYTES
        ));
    }

    let xml = String::from_utf8(buf)
        .map_err(|e| format!("Il payload condiviso non contiene XML UTF-8 valido: {e}"))?;
    Program::from_fprg_xml(&xml)
}

/// Builds a complete FlowgoCraft Web share URL:
/// `https://nicsolas.github.io/FlowgoCraft/[?exam=1&lang=it]#share=<payload>`.
#[allow(dead_code)]
pub fn build_share_url(
    program: &Program,
    exam_mode: bool,
    lang_code: Option<&str>,
) -> Result<String, String> {
    let payload = encode_share_payload(program)?;
    let mut query_parts: Vec<String> = Vec::new();
    if exam_mode {
        query_parts.push("exam=1".to_string());
    }
    if let Some(raw_lang) = lang_code {
        let clean = raw_lang.trim();
        if !clean.is_empty() {
            let safe_lang: String = clean
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !safe_lang.is_empty() {
                query_parts.push(format!("lang={}", safe_lang.to_ascii_lowercase()));
            }
        }
    }

    if query_parts.is_empty() {
        Ok(format!("{SHARE_BASE_URL}#share={payload}"))
    } else {
        Ok(format!(
            "{SHARE_BASE_URL}?{}#share={payload}",
            query_parts.join("&")
        ))
    }
}

/// Extracts the `<payload>` portion from `#share=<payload>`, `share=<payload>`,
/// or a full URL containing `#share=<payload>` (including multi-parameter fragments).
#[allow(dead_code)]
pub fn extract_share_payload_from_hash(hash: &str) -> Option<&str> {
    let trimmed = hash.trim();
    if trimmed.is_empty() {
        return None;
    }
    let fragment = match trimmed.find('#') {
        Some(idx) => &trimmed[idx + 1..],
        None => trimmed,
    };
    for part in fragment.split('&') {
        if part.len() >= 6 && part[..6].eq_ignore_ascii_case("share=") {
            let payload = part[6..].trim();
            if !payload.is_empty() {
                return Some(payload);
            }
        }
    }
    None
}

/// Pure-Rust RFC 4648 Section 5 URL-safe Base64 encoder (no `=` padding).
fn base64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let (chunks, rem) = input.as_chunks::<3>();

    for &[b0, b1, b2] in chunks {
        out.push(B64URL_ALPHABET[(b0 >> 2) as usize] as char);
        out.push(B64URL_ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        out.push(B64URL_ALPHABET[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        out.push(B64URL_ALPHABET[(b2 & 0x3f) as usize] as char);
    }

    match rem {
        [b0] => {
            out.push(B64URL_ALPHABET[(b0 >> 2) as usize] as char);
            out.push(B64URL_ALPHABET[((b0 & 0x03) << 4) as usize] as char);
        }
        [b0, b1] => {
            out.push(B64URL_ALPHABET[(b0 >> 2) as usize] as char);
            out.push(B64URL_ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
            out.push(B64URL_ALPHABET[((b1 & 0x0f) << 2) as usize] as char);
        }
        _ => {}
    }

    out
}

/// Pure-Rust RFC 4648 Section 5 URL-safe Base64 decoder (accepts unpadded and optionally padded input).
fn base64url_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut bytes = input.as_bytes();
    if bytes.len().is_multiple_of(4) {
        if bytes.ends_with(b"==") {
            bytes = &bytes[..bytes.len() - 2];
        } else if bytes.ends_with(b"=") {
            bytes = &bytes[..bytes.len() - 1];
        }
    }

    if bytes.is_empty() {
        return Err("Payload Base64url vuoto.".into());
    }
    if bytes.len() % 4 == 1 {
        return Err("Lunghezza Base64url non valida.".into());
    }

    let decode_val = |b: u8| -> Result<u8, String> {
        match b {
            b'A'..=b'Z' => Ok(b - b'A'),
            b'a'..=b'z' => Ok(b - b'a' + 26),
            b'0'..=b'9' => Ok(b - b'0' + 52),
            b'-' => Ok(62),
            b'_' => Ok(63),
            _ => Err(format!("Carattere Base64url non valido: '{}'.", b as char)),
        }
    };

    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    let (chunks, rem) = bytes.as_chunks::<4>();

    for &[c0, c1, c2, c3] in chunks {
        let v0 = decode_val(c0)?;
        let v1 = decode_val(c1)?;
        let v2 = decode_val(c2)?;
        let v3 = decode_val(c3)?;
        out.push((v0 << 2) | (v1 >> 4));
        out.push(((v1 & 0x0f) << 4) | (v2 >> 2));
        out.push(((v2 & 0x03) << 6) | v3);
    }

    match rem {
        [c0, c1] => {
            let v0 = decode_val(*c0)?;
            let v1 = decode_val(*c1)?;
            if (v1 & 0x0f) != 0 {
                return Err("Bit finali Base64url non canonici.".into());
            }
            out.push((v0 << 2) | (v1 >> 4));
        }
        [c0, c1, c2] => {
            let v0 = decode_val(*c0)?;
            let v1 = decode_val(*c1)?;
            let v2 = decode_val(*c2)?;
            if (v2 & 0x03) != 0 {
                return Err("Bit finali Base64url non canonici.".into());
            }
            out.push((v0 << 2) | (v1 >> 4));
            out.push(((v1 & 0x0f) << 4) | (v2 >> 2));
        }
        _ => {}
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_round_trips_all_lengths_and_byte_values() {
        for len in 0..=64 {
            let data: Vec<u8> = (0..len).map(|i| ((i * 37 + 13) & 0xff) as u8).collect();
            let encoded = base64url_encode(&data);
            assert!(
                encoded
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
                "Encoded output must be strictly URL-safe without padding: {encoded}"
            );
            if data.is_empty() {
                assert!(encoded.is_empty());
            } else {
                let decoded = base64url_decode(&encoded).unwrap();
                assert_eq!(decoded, data);
            }
        }
        // RFC 4648 vectors (unpadded)
        assert_eq!(base64url_encode(b"f"), "Zg");
        assert_eq!(base64url_encode(b"fo"), "Zm8");
        assert_eq!(base64url_encode(b"foo"), "Zm9v");
        assert_eq!(base64url_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64url_encode(&[0xfb, 0xff, 0xfe]), "-__-");
        assert_eq!(base64url_decode("-__-").unwrap(), vec![0xfb, 0xff, 0xfe]);
        // Also accepts standard padded base64url
        assert_eq!(base64url_decode("Zg==").unwrap(), b"f");
        assert_eq!(base64url_decode("Zm8=").unwrap(), b"fo");
    }

    #[test]
    fn round_trips_all_builtin_examples_including_matrix_2d() {
        let examples = [
            Program::new(),
            Program::example_sum_loop(),
            Program::example_turtle_star(),
            Program::example_even_odd(),
            Program::example_max_of_n(),
            Program::example_array_average(),
            Program::example_matrix_2d(),
        ];

        for orig in &examples {
            let payload = encode_share_payload(orig).expect("encode should succeed");
            assert!(
                payload
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
                "Payload must be URL-safe without padding"
            );
            let decoded = decode_share_payload(&payload).expect("decode should succeed");
            assert_eq!(decoded.to_fprg_xml(), orig.to_fprg_xml());
            assert_eq!(decoded.metadata, orig.metadata);
            assert_eq!(decoded.functions.len(), orig.functions.len());
        }
    }

    #[test]
    fn builds_and_extracts_share_urls_with_and_without_params() {
        let prog = Program::example_matrix_2d();

        let plain = build_share_url(&prog, false, None).unwrap();
        assert!(plain.starts_with("https://nicsolas.github.io/FlowgoCraft/#share="));
        let extracted = extract_share_payload_from_hash(&plain).unwrap();
        assert_eq!(
            decode_share_payload(extracted).unwrap().to_fprg_xml(),
            prog.to_fprg_xml()
        );

        let exam_only = build_share_url(&prog, true, None).unwrap();
        assert!(exam_only.starts_with("https://nicsolas.github.io/FlowgoCraft/?exam=1#share="));

        let lang_only = build_share_url(&prog, false, Some("en")).unwrap();
        assert!(lang_only.starts_with("https://nicsolas.github.io/FlowgoCraft/?lang=en#share="));

        let both = build_share_url(&prog, true, Some("IT")).unwrap();
        assert!(both.starts_with("https://nicsolas.github.io/FlowgoCraft/?exam=1&lang=it#share="));

        let empty_lang = build_share_url(&prog, false, Some("   ")).unwrap();
        assert!(empty_lang.starts_with("https://nicsolas.github.io/FlowgoCraft/#share="));

        // Hash extraction variants
        assert_eq!(
            extract_share_payload_from_hash("#share=abc_12-3"),
            Some("abc_12-3")
        );
        assert_eq!(
            extract_share_payload_from_hash("share=abc_12-3"),
            Some("abc_12-3")
        );
        assert_eq!(
            extract_share_payload_from_hash(
                "https://nicsolas.github.io/FlowgoCraft/?exam=1#foo=bar&share=XYZ&baz=1"
            ),
            Some("XYZ")
        );
        assert_eq!(
            extract_share_payload_from_hash("#SHARE=token123"),
            Some("token123")
        );
        assert_eq!(extract_share_payload_from_hash("#share="), None);
        assert_eq!(extract_share_payload_from_hash("#other=123"), None);
        assert_eq!(extract_share_payload_from_hash(""), None);
    }

    #[test]
    fn rejects_malformed_payloads() {
        assert!(decode_share_payload("").is_err());
        assert!(decode_share_payload("   ").is_err());
        assert!(decode_share_payload("a").is_err()); // invalid base64 length % 4 == 1
        assert!(decode_share_payload("not+valid/base64!").is_err());
        assert!(decode_share_payload("abc=def").is_err());
        // Valid base64url, but not a ZIP archive
        let not_zip = base64url_encode(b"this is definitely not a zip archive");
        assert!(decode_share_payload(&not_zip).is_err());

        // Valid ZIP archive, but invalid XML inside
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            writer
                .start_file("p.fprg", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"<not-flowgorithm/>").unwrap();
            writer.finish().unwrap();
        }
        let bad_xml_payload = base64url_encode(&cursor.into_inner());
        assert!(decode_share_payload(&bad_xml_payload).is_err());
    }

    #[test]
    fn rejects_zip_bomb_exceeding_size_cap() {
        // Build a highly compressible >2 MiB payload inside a valid ZIP archive.
        let oversized = vec![b'A'; MAX_DECOMPRESSED_BYTES + 64 * 1024];
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let options = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(9));
            writer.start_file("p.fprg", options).unwrap();
            writer.write_all(&oversized).unwrap();
            writer.finish().unwrap();
        }
        let compressed = cursor.into_inner();
        assert!(
            compressed.len() < 32 * 1024,
            "Oversized test payload should compress tiny like a real zip bomb"
        );
        let bomb_payload = base64url_encode(&compressed);
        let err = decode_share_payload(&bomb_payload).unwrap_err();
        assert!(
            err.contains("limite massimo"),
            "Expected size-cap error, got: {err}"
        );
    }
}
