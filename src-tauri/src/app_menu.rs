use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, WINDOW_SUBMENU_ID};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_opener::OpenerExt;

const OPEN_APP_DATA_DIR_ID: &str = "open_app_data_dir";
const OPEN_DEVTOOLS_ID: &str = "open_devtools";

/// アプリケーションのメニューを作る.
/// 「My English Exercise」と「Window」の 2 つだけを並べる (Menu::default は使わない).
/// macOS では先頭のサブメニューが、アプリ名のメニューとして表示される
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let app_menu = Submenu::with_items(
        app,
        "My English Exercise",
        true,
        &[
            &MenuItem::with_id(
                app,
                OPEN_APP_DATA_DIR_ID,
                "Open App Data Folder",
                true,
                None::<&str>,
            )?,
            &MenuItem::with_id(
                app,
                OPEN_DEVTOOLS_ID,
                "Open Developer Tool",
                true,
                Some("CmdOrCtrl+Alt+I"),
            )?,
            // PredefinedMenuItem: OS 標準の動作を持つ項目. 終了処理を自分で書かなくてよい
            &PredefinedMenuItem::quit(app, Some("Quit"))?,
        ],
    )?;
    // 項目は Menu::default の Window メニューと同じ.
    // WINDOW_SUBMENU_ID を付けると、macOS が標準の Window メニューとして扱う
    let window_menu = Submenu::with_id_and_items(
        app,
        WINDOW_SUBMENU_ID,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            // #[cfg(...)]: 条件に合う OS のときだけ、直後の要素をコンパイルする
            #[cfg(target_os = "macos")]
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    Menu::with_items(app, &[&app_menu, &window_menu])
}

/// メニューのクリックを処理する.
pub fn handle_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    let result = match event.id().as_ref() {
        OPEN_APP_DATA_DIR_ID => open_app_data_dir(app),
        OPEN_DEVTOOLS_ID => open_devtools(app),
        _ => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("メニューの処理に失敗しました: {}", e);
    }
}

/// store (settings.json) の保存先フォルダを開く.
/// tauri-plugin-store は相対パスを AppData 基準で解決するため app_data_dir を開く
fn open_app_data_dir<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    // まだ一度も保存していないとフォルダが無いので作っておく
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// メインウィンドウの開発者ツールを開く.
fn open_devtools<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("メインウィンドウが見つかりません")?;
    window.open_devtools();
    Ok(())
}
