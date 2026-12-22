//! Tải, kiểm SHA256 và cài core an toàn: ghi file tạm → kiểm → rename (NFR-02).

use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Chép `reader` vào `dest`, vừa chép vừa băm. Gọi `progress(đã tải)` sau mỗi khối.
pub fn copy_hashing(
    reader: &mut impl Read,
    dest: &Path,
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
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])?;
        done += n as u64;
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
        // Windows không cho rename đè lên file đang tồn tại ở một số trường hợp.
        let old = dest.with_extension("old");
        let _ = fs::remove_file(&old);
        fs::rename(dest, &old)?;
    }
    fs::rename(tmp, dest)
}

/// Lấy các binary có tên trong `names` ra khỏi file zip, đặt vào `bin_dir`.
/// Chỉ dùng tên file (bỏ thư mục trong zip) nên không thể ghi ra ngoài `bin_dir`.
pub fn extract_binaries(
    zip_path: &Path,
    names: &[&str],
    bin_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let file = File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("File zip lỗi: {e}"))?;
    let mut placed = Vec::new();
    for name in names {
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
        let tmp = bin_dir.join(format!(".{name}.tmp"));
        let dest = bin_dir.join(name);
        let mut out = File::create(&tmp).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        place_executable(&tmp, &dest).map_err(|e| e.to_string())?;
        placed.push(dest);
    }
    Ok(placed)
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

    #[test]
    fn test_US01_copy_hashing_matches_known_sha256() {
        let d = temp_dir("hash");
        let mut seen = 0;
        let sha = copy_hashing(&mut Cursor::new(b"abc".to_vec()), &d.join("f"), |n| {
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
    fn test_US01_bad_checksum_discards_temp_and_keeps_old() {
        let d = temp_dir("bad");
        let dest = d.join("yt-dlp");
        fs::write(&dest, "old").unwrap();
        let tmp = d.join(".yt-dlp.tmp");
        let sha = copy_hashing(&mut Cursor::new(b"new".to_vec()), &tmp, |_| {}).unwrap();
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
        let sha = copy_hashing(&mut Cursor::new(b"new".to_vec()), &tmp, |_| {}).unwrap();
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
        {
            let mut w = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            let opt = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            w.start_file("ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe", opt)
                .unwrap();
            w.write_all(b"FF").unwrap();
            w.start_file("ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe", opt)
                .unwrap();
            w.write_all(b"FP").unwrap();
            w.start_file("../../evil/ffmpeg.exe.txt", opt).unwrap();
            w.write_all(b"X").unwrap();
            w.finish().unwrap();
        }
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let placed = extract_binaries(&zip_path, &["ffmpeg.exe", "ffprobe.exe"], &bin).unwrap();
        assert_eq!(placed.len(), 2);
        assert_eq!(fs::read(bin.join("ffmpeg.exe")).unwrap(), b"FF");
        assert_eq!(fs::read(bin.join("ffprobe.exe")).unwrap(), b"FP");
        assert!(extract_binaries(&zip_path, &["missing"], &bin).is_err());
    }
}
