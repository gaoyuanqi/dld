//! 原子写文件工具：写同目录临时文件后 rename 替换目标，避免产生半截文件

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// 原子写入文件：同目录临时文件写完后 `rename` 替换目标文件
///
/// 写入或替换失败时清理临时文件，目标文件保持原样；Unix 下新建文件权限为 0600
///
/// 失败时统一在错误链外层附加 `写入文件失败：<目标路径>`，内部只描述失败步骤
pub fn write_atomic(path: &Path, content: &[u8]) -> Result<()> {
    let tmp_path = temp_path(path);
    let result = write_temp(&tmp_path, content)
        .and_then(|()| fs::rename(&tmp_path, path).context("替换目标文件失败"));
    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    result.with_context(|| format!("写入文件失败：{}", path.display()))
}

/// 生成同目录临时文件路径
fn temp_path(path: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    if let Some(file_name) = path.file_name() {
        name.push(file_name);
    }
    name.push(format!(".tmp.{}", std::process::id()));
    path.with_file_name(name)
}

/// 写入临时文件并同步到磁盘
fn write_temp(path: &Path, content: &[u8]) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).context("创建临时文件失败")?;
    file.write_all(content).context("写入临时文件失败")?;
    file.sync_all().context("同步临时文件失败")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    // 新建与覆盖写入内容正确，且不残留临时文件
    #[test]
    fn test_write_atomic_creates_and_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.json");

        write_atomic(&path, b"first").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first");

        write_atomic(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");

        // 无临时文件残留
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // Unix 下写入后文件权限应为 0600，已有宽松权限的文件也会被收紧
    #[cfg(unix)]
    #[test]
    fn test_write_atomic_sets_private_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.json");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        write_atomic(&path, b"new").unwrap();

        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    // 替换失败时清理临时文件、保留原目标，错误带统一上下文
    #[test]
    fn test_write_atomic_failure_cleans_temp() {
        let dir = tempfile::tempdir().unwrap();
        // 目标为目录，rename 必然失败
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();

        let err = write_atomic(&target, b"data").unwrap_err();
        let msg = format!("{err:#}");

        // 错误上下文统一为目标路径 + 失败步骤，不暴露临时文件路径
        assert!(
            msg.contains(&format!("写入文件失败：{}", target.display())),
            "{msg}"
        );
        assert!(msg.contains("替换目标文件失败"), "{msg}");
        assert!(!msg.contains(".tmp."), "{msg}");

        // 原目录完好，无临时文件残留
        assert!(target.is_dir());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    // 父目录不存在时创建临时文件失败，错误带统一上下文
    #[test]
    fn test_write_atomic_missing_parent_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("no_such_dir").join("data.json");

        let err = write_atomic(&path, b"data").unwrap_err();
        let msg = format!("{err:#}");

        assert!(
            msg.contains(&format!("写入文件失败：{}", path.display())),
            "{msg}"
        );
        assert!(msg.contains("创建临时文件失败"), "{msg}");
        assert!(!msg.contains(".tmp."), "{msg}");
    }
}
