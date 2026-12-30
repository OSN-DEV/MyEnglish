// https://github.com/mathnya/umya-spreadsheet

use std::io::Read;
use std::path::{Path, PathBuf};
use umya_spreadsheet::{Workbook, Worksheet, reader, writer};

/// AppleDouble 形式 (macOS が作る `._〜` ファイル) の先頭 4 バイト.
const APPLE_DOUBLE_MAGIC: [u8; 4] = [0x00, 0x05, 0x16, 0x07];

/// エクセルブックの読み書きを行う.
/// ブックは開いた時点で全体をメモリに読み込むため、ファイルを開いたままにはしない.
/// 書き込んだ内容は `save` を呼ぶまでファイルに反映されず、保存せずに破棄すると失われる.
pub struct ExcelHandler {
    book: Workbook,
    file_path: PathBuf,
}

impl ExcelHandler {
    /// ブックを開く.
    // AsRef<Path>はPathに変換できるもの、という制約らしい
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path_buf = path.as_ref().to_path_buf();
        let book = reader::xlsx::read(&path_buf)
            .map_err(|e| format!("Excelのオープンに失敗しました: {:?}", e))?;

        Ok(Self {
            book,
            file_path: path_buf,
        })
    }

    /// ブックを作成する.
    pub fn create_new<P: AsRef<Path>>(path: P) -> Self {
        let book = umya_spreadsheet::new_file();
        Self {
            book,
            file_path: path.as_ref().to_path_buf(),
        }
    }

    /// シートを追加する.
    pub fn add_sheet(&mut self, sheet_name: &str) -> Result<(), String> {
        self.book
            .new_sheet(sheet_name)
            .map_err(|e| format!("シート '{}' の追加に失敗しました: {:?}", sheet_name, e))?;
        Ok(())
    }

    /// 読み込み用にシートを取得する.
    /// 返したシートを使っている間は、同じブックへの書き込みや保存はできない.
    pub fn sheet(&self, sheet_name: &str) -> Result<Sheet<'_>, String> {
        let sheet = self
            .book
            .sheet_by_name(sheet_name)
            .map_err(|e| format!("シート '{}' の取得に失敗しました: {:?}", sheet_name, e))?;
        Ok(Sheet { sheet })
    }

    /// 読み書き用にシートを取得する.
    /// 返したシートを使っている間は、他のシートの取得や保存はできない.
    pub fn sheet_mut(&mut self, sheet_name: &str) -> Result<SheetMut<'_>, String> {
        let sheet = self
            .book
            .sheet_by_name_mut(sheet_name)
            .map_err(|e| format!("シート '{}' の取得に失敗しました: {:?}", sheet_name, e))?;
        Ok(SheetMut { sheet })
    }

    /// ブックをファイルに保存する.
    /// 失敗してもインスタンスは残るため、同じ内容で再試行できる.
    pub fn save(&self) -> Result<(), String> {
        writer::xlsx::write(&self.book, &self.file_path)
            .map_err(|e| format!("Excelの保存に失敗しました: {:?}", e))?;
        // ブックの保存は済んでいるので、隠しファイルを消せなくても保存は成功として扱う
        if let Err(e) = remove_apple_double(&self.file_path) {
            eprintln!("隠しファイル (._) の削除に失敗しました: {}", e);
        }
        Ok(())
    }
}

/// ブックに対応する隠しファイル `._{ファイル名}` を削除する (無ければ何もしない).
/// Windows の共有フォルダなど、拡張属性を保存できない場所に書き込むと macOS が自動で作る.
/// 同じ名前の無関係なファイルを消さないよう、中身が AppleDouble 形式のときだけ削除する
fn remove_apple_double(book_path: &Path) -> std::io::Result<()> {
    // let ... else: パターンに合わなければ else 側で抜ける
    let Some(file_name) = book_path.file_name() else {
        return Ok(());
    };
    let mut hidden_name = std::ffi::OsString::from("._");
    hidden_name.push(file_name);
    let hidden_path = book_path.with_file_name(hidden_name);

    if !hidden_path.is_file() {
        return Ok(());
    }
    let mut magic = [0u8; 4];
    // 開いたファイルはこの文の終わりで閉じられる (Windows では開いたままだと削除できない)
    std::fs::File::open(&hidden_path)?.read_exact(&mut magic)?;
    if magic == APPLE_DOUBLE_MAGIC {
        std::fs::remove_file(&hidden_path)?;
    }
    Ok(())
}

/// 読み込み用のシート (`ExcelHandler::sheet` で取得).
pub struct Sheet<'a> {
    sheet: &'a Worksheet,
}

impl Sheet<'_> {
    /// 指定したセルの値を取得する.
    /// @param cell_address セル番地 ("A1" など)
    pub fn get_cell(&self, cell_address: &str) -> String {
        self.sheet.value(cell_address)
    }

    /// 行・列を指定してセルの値を取得する.
    /// @param row 行番号 (1 始まり)
    /// @param col 列番号 (1 始まり、A 列 = 1)
    pub fn get_cell_rc(&self, row: u32, col: u32) -> String {
        // umya-spreadsheet の座標は (列, 行) の順
        self.sheet.value((col, row))
    }

    /// 行・列を指定してセルの値を取得し、型を変換する.
    /// 変換できない場合は、シート名・行番号・項目名を含むエラーを返す.
    /// @param field_name エラーメッセージに出す項目名
    pub fn parse_cell<T: std::str::FromStr>(
        &self,
        row: u32,
        col: u32,
        field_name: &str,
    ) -> Result<T, String> {
        let value = self.get_cell_rc(row, col);
        value
            .parse::<T>()
            .map_err(|_| self.convert_error(row, field_name, &value))
    }

    /// 型の変換に失敗したときのエラーメッセージを作る.
    pub fn convert_error(&self, row: u32, field_name: &str, value: &str) -> String {
        format!(
            "シート '{}' の {} 行目 ({}) の値 '{}' を変換できません",
            self.sheet.name(),
            row,
            field_name,
            value
        )
    }
}

/// 読み書き用のシート (`ExcelHandler::sheet_mut` で取得).
pub struct SheetMut<'a> {
    sheet: &'a mut Worksheet,
}

impl SheetMut<'_> {
    /// 読み込み用のシートとして扱う (値の取得は `Sheet` のメソッドを使う).
    pub fn as_sheet(&self) -> Sheet<'_> {
        Sheet { sheet: self.sheet }
    }

    /// 指定したセルに値を設定する.
    /// @param cell_address セル番地 ("A1" など)
    /// @param value 設定する値
    pub fn set_cell(&mut self, cell_address: &str, value: &str) {
        self.sheet.cell_mut(cell_address).set_value(value);
    }

    /// 行・列を指定してセルに値を設定する.
    /// @param row 行番号 (1 始まり)
    /// @param col 列番号 (1 始まり、A 列 = 1)
    /// @param value 設定する値
    pub fn set_cell_rc(&mut self, row: u32, col: u32, value: &str) {
        // umya-spreadsheet の座標は (列, 行) の順
        self.sheet.cell_mut((col, row)).set_value(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト用の一時ファイルのパスを返す.
    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "my_english_test_{}_{}.xlsx",
            name,
            std::process::id()
        ))
    }

    #[test]
    fn 書き込んで保存した値を読み込める() {
        let path = temp_path("save_and_open");
        let mut excel = ExcelHandler::create_new(&path);
        {
            let mut sheet = excel.sheet_mut("Sheet1").unwrap();
            sheet.set_cell("A1", "hello");
            sheet.set_cell_rc(2, 3, "world"); // C2
            assert_eq!(sheet.as_sheet().get_cell("A1"), "hello");
        }
        excel.save().unwrap();

        let reopened = ExcelHandler::open(&path).unwrap();
        let sheet = reopened.sheet("Sheet1").unwrap();
        assert_eq!(sheet.get_cell("A1"), "hello");
        assert_eq!(sheet.get_cell_rc(1, 1), "hello");
        assert_eq!(sheet.get_cell("C2"), "world");
        assert_eq!(sheet.get_cell_rc(2, 3), "world");

        std::fs::remove_file(&path).ok();
    }

    /// ブックに対応する隠しファイルを作り、保存後にも残っているかを返す.
    fn is_hidden_file_left_after_save(name: &str, content: &[u8]) -> bool {
        let path = temp_path(name);
        let file_name = path.file_name().unwrap().to_str().unwrap();
        let hidden_path = path.with_file_name(format!("._{}", file_name));
        std::fs::write(&hidden_path, content).unwrap();

        ExcelHandler::create_new(&path).save().unwrap();

        assert!(path.exists());
        let is_left = hidden_path.exists();
        std::fs::remove_file(&hidden_path).ok();
        std::fs::remove_file(&path).ok();
        is_left
    }

    #[test]
    fn 保存すると_macos_の隠しファイルを削除する() {
        let content = [0x00, 0x05, 0x16, 0x07, 0x00, 0x02];
        assert!(!is_hidden_file_left_after_save("apple_double", &content));
    }

    #[test]
    fn 形式が違う同名のファイルは削除しない() {
        assert!(is_hidden_file_left_after_save("not_apple_double", b"memo text"));
    }

    #[test]
    fn 存在しないシートは取得できない() {
        let mut excel = ExcelHandler::create_new(temp_path("missing_sheet"));
        assert!(excel.sheet("NotExist").is_err());
        assert!(excel.sheet_mut("NotExist").is_err());
    }

    #[test]
    fn 変換できない値はシート名と行番号を含むエラーになる() {
        let mut excel = ExcelHandler::create_new(temp_path("parse_error"));
        excel.sheet_mut("Sheet1").unwrap().set_cell_rc(3, 1, "abc");
        let sheet = excel.sheet("Sheet1").unwrap();
        let error = sheet.parse_cell::<u32>(3, 1, "playCount").unwrap_err();
        assert!(
            error.contains("Sheet1") && error.contains("3 行目") && error.contains("playCount")
        );
    }
}
