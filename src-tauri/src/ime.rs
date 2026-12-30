//! 日本語入力 (IME) の有効・無効の切り替え (macOS のみ).
//! WebKit には IME を無効にする HTML / CSS の機能が無いため、macOS の API を直接呼ぶ.

use tauri::WebviewWindow;

/// ウィンドウ内の入力で IME を使えるかどうかを切り替える.
/// false にすると英字の入力ソースだけに制限し、true にすると制限前の入力ソースへ戻す
#[cfg(target_os = "macos")]
pub fn set_enabled(window: &WebviewWindow, is_enabled: bool) -> Result<(), String> {
    // with_webview に渡した処理はメインスレッドで実行される (画面の API はメインスレッド専用)
    window
        .with_webview(move |webview| {
            // unsafe: 生ポインタの参照など、安全性をコンパイラが確認できない処理を書くためのブロック.
            // inner() は WKWebView (NSView のサブクラス) を指し、この処理の間は生存している
            let view: &objc2_app_kit::NSView = unsafe { &*webview.inner().cast() };
            macos::apply(view, is_enabled);
        })
        .map_err(|e| e.to_string())
}

/// macOS 以外では何もしない (全角数字はフロントで半角に変換される)
#[cfg(not(target_os = "macos"))]
pub fn set_enabled(_window: &WebviewWindow, _is_enabled: bool) -> Result<(), String> {
    Ok(())
}

/// IME を無効にしたままなら、元の入力ソースへ戻す (アプリの終了時に使う. メインスレッドから呼ぶこと)
pub fn restore() {
    #[cfg(target_os = "macos")]
    macos::restore();
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2_app_kit::{NSAllRomanInputSourcesLocaleIdentifier, NSTextInputContext, NSView};
    use objc2_foundation::NSArray;
    use std::cell::RefCell;
    use std::ffi::c_void;

    // extern "C": 他の言語 (ここでは macOS の Carbon) で作られた関数を呼ぶための宣言.
    // 入力ソースは中身を触らないので、型の無いポインタ (*const c_void) で受け渡す
    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> *const c_void;
        fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> *const c_void;
        fn TISSelectInputSource(source: *const c_void) -> i32;
        fn CFRelease(object: *const c_void);
    }

    /// 入力ソース (「ABC」「日本語」などの入力方法)
    struct InputSource(*const c_void);

    impl InputSource {
        /// 現在の入力ソース
        fn current() -> Self {
            Self(unsafe { TISCopyCurrentKeyboardInputSource() })
        }

        /// 英字入力の入力ソース (「ABC」など、最後に使ったもの)
        fn ascii() -> Self {
            Self(unsafe { TISCopyCurrentASCIICapableKeyboardLayoutInputSource() })
        }

        fn select(&self) {
            if !self.0.is_null() {
                unsafe { TISSelectInputSource(self.0) };
            }
        }
    }

    // Drop: 値が不要になったときに自動で呼ばれる後始末. Copy 系の関数で得たものは自分で解放する
    impl Drop for InputSource {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    /// IME を無効にしている間、元に戻すために覚えておく情報
    struct Disabled {
        previous_source: InputSource,
        /// 制限をかけた入力欄の情報. フォーカスが外れた後は view から取れないので持っておく
        context: Option<Retained<NSTextInputContext>>,
    }

    // thread_local!: スレッドごとに持つ変数. メインスレッドからしか使わないのでロックは不要.
    // RefCell: 共有している値を、実行時に借用をチェックしながら書き換えるための入れ物
    thread_local! {
        /// IME を無効にしていなければ None
        static DISABLED: RefCell<Option<Disabled>> = const { RefCell::new(None) };
    }

    pub fn restore() {
        // take: 中身を取り出して None に戻す
        if let Some(disabled) = DISABLED.take() {
            if let Some(context) = &disabled.context {
                context.setAllowedInputSourceLocales(None);
            }
            disabled.previous_source.select();
        }
    }

    pub fn apply(view: &NSView, is_enabled: bool) {
        if is_enabled {
            restore();
            return;
        }
        // 既に無効なら何もしない (最初に覚えた入力ソースを上書きしないため)
        if DISABLED.with_borrow(|disabled| disabled.is_some()) {
            return;
        }
        let previous_source = InputSource::current();
        InputSource::ascii().select();
        // 英字以外の入力ソースを選べないように制限する.
        // 制限だけでは切り替わらないことがあるため、上で英字入力を選んでおく
        let context = view.inputContext();
        if let Some(context) = &context {
            // 外部 (macOS) で定義された定数の参照なので unsafe が必要
            let roman = unsafe { NSAllRomanInputSourcesLocaleIdentifier };
            context.setAllowedInputSourceLocales(Some(&NSArray::from_slice(&[roman])));
        }
        DISABLED.set(Some(Disabled {
            previous_source,
            context,
        }));
    }
}
