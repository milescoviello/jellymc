use std::fs::OpenOptions;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

const CONTAINERS: [&[u8; 4]; 5] = [b"moov", b"trak", b"mdia", b"minf", b"stbl"];

fn apple_tag(tag: &[u8]) -> Option<&'static [u8; 4]> {
    match tag {
        b"hev1" => Some(b"hvc1"),
        b"dvhe" => Some(b"dvh1"),
        _ => None,
    }
}

struct BoxHeader {
    kind: [u8; 4],
    size: u64,
    header_size: usize,
}

fn box_header(bytes: &[u8], offset: usize, limit: u64) -> Option<BoxHeader> {
    if bytes.len() < offset + 8 {
        return None;
    }
    let mut size = u64::from(u32::from_be_bytes(bytes[offset..offset + 4].try_into().ok()?));
    let kind: [u8; 4] = bytes[offset + 4..offset + 8].try_into().ok()?;
    let mut header_size = 8;
    if size == 1 {
        if bytes.len() < offset + 16 {
            return None;
        }
        size = u64::from_be_bytes(bytes[offset + 8..offset + 16].try_into().ok()?);
        header_size = 16;
    } else if size == 0 {
        size = limit;
    }
    if size < header_size as u64 || size > limit {
        return None;
    }
    Some(BoxHeader {
        kind,
        size,
        header_size,
    })
}

pub fn retag(bytes: &mut [u8], start: usize, end: usize) -> Vec<usize> {
    let mut changed = Vec::new();
    let mut offset = start;
    while offset + 8 <= end {
        let Some(found) = box_header(bytes, offset, (end - offset) as u64) else {
            break;
        };
        let box_end = offset + found.size as usize;
        if CONTAINERS.contains(&&found.kind) {
            changed.extend(retag(bytes, offset + found.header_size, box_end));
        } else if &found.kind == b"stsd" {
            let mut entry = offset + found.header_size + 8;
            while entry + 8 <= box_end {
                let Some(sample) = box_header(bytes, entry, (box_end - entry) as u64) else {
                    break;
                };
                if let Some(tag) = apple_tag(&sample.kind) {
                    bytes[entry + 4..entry + 8].copy_from_slice(tag);
                    changed.push(entry + 4);
                }
                entry += sample.size as usize;
            }
        }
        offset = box_end;
    }
    changed
}

pub fn retag_hevc(path: &Path) -> io::Result<usize> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let length = file.seek(SeekFrom::End(0))?;
    let mut offset = 0u64;
    while offset + 8 <= length {
        file.seek(SeekFrom::Start(offset))?;
        let mut header = vec![0u8; 16.min((length - offset) as usize)];
        file.read_exact(&mut header)?;
        let Some(found) = box_header(&header, 0, length - offset) else {
            break;
        };
        if &found.kind == b"moov" {
            let mut moov = vec![0u8; found.size as usize];
            file.seek(SeekFrom::Start(offset))?;
            file.read_exact(&mut moov)?;
            let moov_length = moov.len();
            let changed = retag(&mut moov, found.header_size, moov_length);
            for position in &changed {
                file.seek(SeekFrom::Start(offset + *position as u64))?;
                file.write_all(&moov[*position..*position + 4])?;
            }
            return Ok(changed.len());
        }
        offset += found.size;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server_head() -> Vec<u8> {
        std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/converted-hevc-head.mp4"
        ))
        .unwrap()
    }

    fn count(tag: &[u8], bytes: &[u8]) -> usize {
        bytes.windows(tag.len()).filter(|window| *window == tag).count()
    }

    #[test]
    fn retags_the_servers_hevc_for_av_player() {
        let mut bytes = server_head();
        assert_eq!(count(b"hev1", &bytes), 1);
        let length = bytes.len();
        let changed = retag(&mut bytes, 0, length);
        assert_eq!(changed.len(), 1);
        assert_eq!(count(b"hev1", &bytes), 0);
        assert_eq!(count(b"hvc1", &bytes), 1);
        assert_eq!(bytes.len(), server_head().len());
    }

    #[test]
    fn fixes_the_file_in_place_once() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("retag.mp4");
        let mut data = server_head();
        data.extend_from_slice(&[0, 0, 0, 16]);
        data.extend_from_slice(b"mdat");
        data.extend_from_slice(&[7; 8]);
        std::fs::write(&file, &data).unwrap();
        assert_eq!(retag_hevc(&file).unwrap(), 1);
        let fixed = std::fs::read(&file).unwrap();
        assert_eq!(count(b"hvc1", &fixed), 1);
        assert_eq!(fixed.len(), data.len());
        assert_eq!(fixed[fixed.len() - 8..], [7; 8]);
        assert_eq!(retag_hevc(&file).unwrap(), 0);
    }

    #[test]
    fn leaves_anything_else_alone() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("retag.mkv");
        let mut junk = vec![0x1a, 0x45, 0xdf, 0xa3];
        junk.extend_from_slice(&[0xff; 60]);
        std::fs::write(&file, &junk).unwrap();
        assert_eq!(retag_hevc(&file).unwrap(), 0);
        assert_eq!(std::fs::read(&file).unwrap(), junk);
        let mut truncated = server_head()[..200].to_vec();
        let length = truncated.len();
        assert!(retag(&mut truncated, 0, length).is_empty());
    }
}
