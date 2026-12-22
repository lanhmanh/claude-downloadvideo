//! Tải, kiểm SHA256 và cài core an toàn: ghi file tạm → kiểm → rename (NFR-02).

use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Trần dung lượng một file core tải về (chống đầy ổ khi nguồn trả dữ liệu bất thường).
pub const MAX_DOWNLOAD_BYTES: u64 = 500 * 1024 * 1024;

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Chép `reader` vào `dest`, vừa chép vừa băm. Gọi `progress(đã tải)` sau mỗi khối.
/// Vượt `max_bytes` thì dừng và trả lỗi.
pub fn copy_hashing(
    reader: &mut impl Read,
    dest: &Path,
    max_bytes: u64,
    mut progress: impl FnMut(u64),
) -> io::Result<String> {
    let mut file = File::create(dest)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        done += n as u64;
        if done > max_bytes {
            return Err(io::Error::other(format!(
                "File vượt quá {} MB, đã dừng tải",
                max_bytes / 1_048_576
            )));
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])?;
        progress(done);
    }
    file.sync_all()?;
    Ok(to_hex(&hasher.finalize()))
}

/// Kiểm SHA256. Sai thì xóa file tạm và báo lỗi, không đụng tới bản đang dùng.
pub fn verify_or_discard(tmp: &Path, actual: &str, expected: &str) -> Result<(), String> {
    if actual.eq_ignore_ascii_case(expected.trim()) {
        return Ok(());
    }
    let _ = fs::remove_file(tmp);
    Err(format!(
        "Sai checksum SHA256 cho {}: mong đợi {}, nhận {}. Đã hủy, giữ nguyên bản cũ.",
        tmp.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        expected.trim(),
        actual
    ))
}

/// Đặt file tạm vào vị trí cuối cùng (thay bản cũ), cấp quyền chạy.
pub fn place_executable(tmp: &Path, dest: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(windows)]
    if dest.exists() {
        // Windows không cho rename đè lên file đang tồn tại ở một số trường hợp:
        // đổi bản cũ sang .old, thay, lỗi thì trả bản cũ về.
        let old = dest.with_extension("old");
        let _ = fs::remove_file(&old);
        fs::rename(dest, &old)?;
        if let Err(e) = fs::rename(tmp, dest) {
            let _ = fs::rename(&old, dest);
            return Err(e);
        }
        return Ok(());
    }
    fs::rename(tmp, dest)
}

/// Lấy các binary có tên trong `names` ra khỏi file zip, đặt vào `bin_dir`.
/// Tên đích lấy từ `names` (hằng của app), không lấy từ zip, nên không thể ghi ra ngoài `bin_dir`.
/// Giải nén hết ra file tạm rồi mới thay để các binary không lệch phiên bản; lỗi thì dọn file tạm.
pub fn extract_binaries(
    zip_path: &Path,
    names: &[&str],
    bin_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    extract_binaries_limited(zip_path, names, bin_dir, MAX_DOWNLOAD_BYTES)
}

fn extract_binaries_limited(
    zip_path: &Path,
    names: &[&str],
    bin_dir: &Path,
    max_bytes: u64,
) -> Result<Vec<PathBuf>, String> {
    let temps: Vec<PathBuf> = names
        .iter()
        .map(|n| bin_dir.join(format!(".{n}.tmp")))
        .collect();
    let result = extract_to_temps(zip_path, names, &temps, max_bytes).and_then(|_| {
        let mut placed = Vec::new();
        for (name, tmp) in names.iter().zip(&temps) {
            let dest = bin_dir.join(name);
            place_executable(tmp, &dest).map_err(|e| e.to_string())?;
            placed.push(dest);
        }
        Ok(placed)
    });
    if result.is_err() {
        for t in &temps {
            let _ = fs::remove_file(t);
        }
    }
    result
}

fn extract_to_temps(
    zip_path: &Path,
    names: &[&str],
    temps: &[PathBuf],
    max_bytes: u64,
) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("File zip lỗi: {e}"))?;
    for (name, tmp) in names.iter().zip(temps) {
        let index = (0..archive.len()).find(|&i| {
            archive
                .by_index(i)
                .ok()
                .and_then(|f| {
                    let file_name = f.name().ok()?.rsplit('/').next()?.to_string();
                    Some(f.is_file() && file_name == *name)
                })
                .unwrap_or(false)
        });
        let Some(i) = index else {
            return Err(format!("Không thấy {name} trong file zip"));
        };
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let mut out = File::create(tmp).map_err(|e| e.to_string())?;
        // Đọc tối đa max+1 byte: vượt trần thì báo lỗi, không cắt ngắn trong im lặng.
        let mut limited = (&mut entry).take(max_bytes + 1);
        let copied = io::copy(&mut limited, &mut out).map_err(|e| e.to_string())?;
        if copied > max_bytes {
            return Err(format!(
                "{name} trong zip vượt quá {} MB, đã hủy",
                max_bytes / 1_048_576
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dv-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
        let mut w = zip::ZipWriter::new(File::create(path).unwrap());
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in files {
            w.start_file(*name, opt).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn test_US01_copy_hashing_matches_known_sha256() {
        let d = temp_dir("hash");
        let mut seen = 0;
        let sha = copy_hashing(&mut Cursor::new(b"abc".to_vec()), &d.join("f"), 10, |n| {
            seen = n
        })
        .unwrap();
        assert_eq!(
            sha,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(seen, 3);
    }

    #[test]
    fn test_US01_download_over_size_limit_is_rejected() {
        let d = temp_dir("cap");
        let err =
            copy_hashing(&mut Cursor::new(vec![0u8; 100]), &d.join("f"), 50, |_| {}).unwrap_err();
        assert!(err.to_string().contains("vượt quá"));
    }

    #[test]
    fn test_US01_bad_checksum_discards_temp_and_keeps_old() {
        let d = temp_dir("bad");
        let dest = d.join("yt-dlp");
        fs::write(&dest, "old").unwrap();
        let tmp = d.join(".yt-dlp.tmp");
        let sha = copy_hashing(&mut Cursor::new(b"new".to_vec()), &tmp, 10, |_| {}).unwrap();
        let err = verify_or_discard(&tmp, &sha, &"0".repeat(64)).unwrap_err();
        assert!(err.contains("Sai checksum"));
        assert!(!tmp.exists());
        assert_eq!(fs::read_to_string(&dest).unwrap(), "old");
    }

    #[test]
    fn test_US01_good_checksum_replaces_and_is_executable() {
        let d = temp_dir("good");
        let dest = d.join("yt-dlp");
        fs::write(&dest, "old").unwrap();
        let tmp = d.join(".yt-dlp.tmp");
        let sha = copy_hashing(&mut Cursor::new(b"new".to_vec()), &tmp, 10, |_| {}).unwrap();
        verify_or_discard(&tmp, &sha, &sha.to_uppercase()).unwrap();
        place_executable(&tmp, &dest).unwrap();
        assert_eq!(fs::read_to_string(&dest).unwrap(), "new");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&dest).unwrap().permissions().mode() & 0o777,
                0o755
            );
        }
    }

    #[test]
    fn test_US01_extract_binaries_from_nested_zip() {
        let d = temp_dir("zip");
        let zip_path = d.join("ff.zip");
        write_zip(
            &zip_path,
            &[
                ("ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe", b"FF"),
                ("ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe", b"FP"),
                ("../../evil/ffmpeg.exe.txt", b"X"),
            ],
        );
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let placed = extract_binaries(&zip_path, &["ffmpeg.exe", "ffprobe.exe"], &bin).unwrap();
        assert_eq!(placed.len(), 2);
        assert_eq!(fs::read(bin.join("ffmpeg.exe")).unwrap(), b"FF");
        assert_eq!(fs::read(bin.join("ffprobe.exe")).unwrap(), b"FP");
        assert!(!d.join("evil").exists());
    }

    #[test]
    fn test_US01_oversized_zip_entry_is_rejected_not_truncated() {
        let d = temp_dir("bigentry");
        let zip_path = d.join("ff.zip");
        write_zip(&zip_path, &[("ffmpeg", &[7u8; 64])]);
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("ffmpeg"), "OLD").unwrap();
        let err = extract_binaries_limited(&zip_path, &["ffmpeg"], &bin, 32).unwrap_err();
        assert!(err.contains("vượt quá"));
        assert_eq!(fs::read_to_string(bin.join("ffmpeg")).unwrap(), "OLD");
        assert!(!bin.join(".ffmpeg.tmp").exists());
        let ok = extract_binaries_limited(&zip_path, &["ffmpeg"], &bin, 64).unwrap();
        assert_eq!(ok.len(), 1);
    }

    #[test]
    fn test_US01_partial_zip_keeps_old_binaries_and_cleans_temps() {
        let d = temp_dir("partial");
        let zip_path = d.join("ff.zip");
        write_zip(&zip_path, &[("bin/ffmpeg", b"NEW")]);
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("ffmpeg"), "OLD").unwrap();
        assert!(extract_binaries(&zip_path, &["ffmpeg", "ffprobe"], &bin).is_err());
        assert_eq!(fs::read_to_string(bin.join("ffmpeg")).unwrap(), "OLD");
        assert!(!bin.join(".ffmpeg.tmp").exists() && !bin.join(".ffprobe.tmp").exists());
    }
}
