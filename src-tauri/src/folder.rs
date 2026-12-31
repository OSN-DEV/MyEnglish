//! エクセルの格納フォルダを OS のファイル管理アプリ (Finder / エクスプローラー) で表示する.

use std::path::{Path, PathBuf};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

/// 表示の仕方.
/// PartialEq は `==` での比較、Debug は失敗時の値の表示に必要 (どちらもテストの assert_eq! で使う)
#[derive(Debug, PartialEq)]
enum FolderTarget {
    /// フォルダを開き、このファイルを選択した状態にする
    SelectFile(PathBuf),
    /// ファイルが無いので、フォルダだけを開く
    OpenFolder(PathBuf),
}

/// ファイルの格納フォルダを表示する.
pub fn show_containing_folder(app: &AppHandle, file_path: &str) -> Result<(), String> {
    match resolve_target(Path::new(file_path))? {
        FolderTarget::SelectFile(file) => app.opener().reveal_item_in_dir(file),
        FolderTarget::OpenFolder(folder) => app
            .opener()
            .open_path(folder.to_string_lossy(), None::<&str>),
    }
    .map_err(|e| e.to_string())
}

/// ファイル・フォルダの有無から、表示の仕方を決める. フォルダも無ければエラーを返す.
fn resolve_target(file: &Path) -> Result<FolderTarget, String> {
    if file.exists() {
        return Ok(FolderTarget::SelectFile(file.to_path_buf()));
    }
    // parent は親フォルダを Option で返す. filter は、条件を満たさない Some を None に変える
    match file.parent().filter(|folder| folder.is_dir()) {
        Some(folder) => Ok(FolderTarget::OpenFolder(folder.to_path_buf())),
        None => Err(format!("フォルダが見つかりません: {}", file.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// テストごとに専用の一時フォルダを作る
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("my-english-folder-test-{}", name));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ファイルがあれば選択して表示する() {
        let file = temp_dir("file").join("教材.xlsx");
        fs::write(&file, b"").unwrap();
        assert_eq!(resolve_target(&file), Ok(FolderTarget::SelectFile(file.clone())));
    }

    #[test]
    fn ファイルが無ければフォルダだけを開く() {
        let dir = temp_dir("folder");
        assert_eq!(
            resolve_target(&dir.join("無い.xlsx")),
            Ok(FolderTarget::OpenFolder(dir))
        );
    }

    #[test]
    fn フォルダも無ければエラーにする() {
        let file = temp_dir("none").join("無いフォルダ").join("無い.xlsx");
        assert!(resolve_target(&file).is_err());
    }
}
