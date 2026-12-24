//! 文件工具：原子写入（临时文件 + rename）与单实例文件锁

use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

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

/// 尝试获取文件独占锁，成功返回持有锁的文件句柄
///
/// 句柄关闭或进程退出时自动释放锁；已被其他句柄占用时返回错误
/// Unix 下新建锁文件权限为 0600
pub fn try_lock_file(path: &Path) -> Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let file = options
        .open(path)
        .with_context(|| format!("打开锁文件失败：{}", path.display()))?;

    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(fs::TryLockError::WouldBlock) => {
            bail!("获取文件锁失败（{}）：已有其他实例正在运行", path.display())
        }
        Err(fs::TryLockError::Error(e)) => {
            Err(e).with_context(|| format!("获取文件锁失败：{}", path.display()))
        }
    }
}

/// 清理目录中崩溃残留的原子写临时文件（`.<文件名>.tmp.<pid>`）
///
/// 需在持有单实例锁后调用，避免误删其他实例正在写入的临时文件
pub fn cleanup_stale_temp_files(dir: &Path) -> Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => {
            return Err(e).with_context(|| format!("读取目录失败：{}", dir.display()));
        }
    };

    for entry in entries {
        let entry = entry.with_context(|| format!("读取目录项失败：{}", dir.display()))?;
        let file_type = entry
            .file_type()
            .with_context(|| format!("读取文件类型失败：{}", entry.path().display()))?;
        if !file_type.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !is_temp_file_name(name) {
            continue;
        }
        let path = entry.path();
        fs::remove_file(&path).with_context(|| format!("删除临时文件失败：{}", path.display()))?;
    }

    Ok(())
}

/// 是否为原子写临时文件名：`.<原名>.tmp.<纯数字pid>`
fn is_temp_file_name(name: &str) -> bool {
    let Some((prefix, pid)) = name.rsplit_once(".tmp.") else {
        return false;
    };
    prefix.len() > 1
        && prefix.starts_with('.')
        && !pid.is_empty()
        && pid.chars().all(|c| c.is_ascii_digit())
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

    // 独占锁：持有期间再次获取失败，释放后可重新获取
    #[test]
    fn test_try_lock_file_conflict_and_release() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dld.lock");

        let first = try_lock_file(&path).unwrap();
        assert!(try_lock_file(&path).is_err());

        drop(first);
        let second = try_lock_file(&path).unwrap();
        drop(second);
    }

    // Unix 下锁文件权限应为 0600
    #[cfg(unix)]
    #[test]
    fn test_try_lock_file_private_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dld.lock");
        let _lock = try_lock_file(&path).unwrap();

        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    // 临时文件名识别：.<原名>.tmp.<纯数字pid>
    #[test]
    fn test_is_temp_file_name() {
        assert!(is_temp_file_name(".cookies.json.tmp.12345"));
        assert!(is_temp_file_name(".123456.json.tmp.1"));
        // 非临时文件
        assert!(!is_temp_file_name("cookies.json"));
        assert!(!is_temp_file_name(".dld.lock"));
        assert!(!is_temp_file_name(".tmp.123"));
        assert!(!is_temp_file_name(".foo.tmp."));
        assert!(!is_temp_file_name(".foo.tmp.abc"));
        assert!(!is_temp_file_name(".foo.tmp.12a"));
    }

    // 只删除匹配的临时文件，普通文件与其他文件保留
    #[test]
    fn test_cleanup_stale_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let stale1 = dir.path().join(".cookies.json.tmp.123");
        let stale2 = dir.path().join(".global_config.json.tmp.456");
        let normal = dir.path().join("cookies.json");
        let other = dir.path().join(".foo.tmp.abc");
        let subdir = dir.path().join(".dir.tmp.1");
        for f in [&stale1, &stale2, &normal, &other] {
            fs::write(f, b"data").unwrap();
        }
        fs::create_dir(&subdir).unwrap();

        cleanup_stale_temp_files(dir.path()).unwrap();

        assert!(!stale1.exists());
        assert!(!stale2.exists());
        assert!(normal.exists());
        assert!(other.exists());
        assert!(subdir.is_dir());
    }

    // 目录不存在时无操作成功
    #[test]
    fn test_cleanup_stale_temp_files_missing_dir_ok() {
        let dir = tempfile::tempdir().unwrap();
        assert!(cleanup_stale_temp_files(&dir.path().join("missing")).is_ok());
    }
}
