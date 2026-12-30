import { invoke } from "@tauri-apps/api/core";

/**
 * 切り替えを実行するまでの待ち時間 (ミリ秒).
 * フォーカス直後は WebKit 側の入力の準備ができておらず、切り替えが効かないため少し待つ
 */
const SWITCH_DELAY_MS = 100;

let timerId: number | undefined;

/**
 * 日本語入力 (IME) の有効・無効を切り替える (macOS 以外では何も起きない).
 * 続けて呼ばれた場合は最後の指定だけを実行する (入力欄の間を移動したときに、いちいち元へ戻さない).
 * 失敗しても入力は続けられるので、エラーはログに出すだけにする.
 * @param isEnabled false: 英字入力だけに制限、true: 制限前の入力方法に戻す
 */
export const switchIme = (isEnabled: boolean): void => {
  window.clearTimeout(timerId);
  timerId = window.setTimeout(() => {
    invoke<void>("set_ime_enabled", { isEnabled }).catch((error) =>
      console.error("IME の切り替えに失敗しました:", error),
    );
  }, SWITCH_DELAY_MS);
};
