/** 入力できる最大の桁数. Rust 側の u32 に収まらない値で書き戻しに失敗するのを防ぐ */
const MAX_DIGITS = 4;

/**
 * 入力された文字列を半角数字だけにする.
 * 全角数字は半角に変換し、数字以外は取り除く. 最大桁数を超えた分は切り捨てる.
 * @param text 入力された文字列
 */
export const toDigits = (text: string): string =>
  text
    // 全角の ０〜９ は、文字コードが半角より 0xFEE0 だけ大きい
    .replace(/[０-９]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0xfee0))
    .replace(/[^0-9]/g, "")
    .slice(0, MAX_DIGITS);

/**
 * 半角数字だけの文字列を数値にする.
 * @param digits `toDigits` を通した文字列
 * @param min 最小値
 * @returns 数値. 空、または最小値未満なら null
 */
export const parseCount = (digits: string, min: number): number | null => {
  if (digits === "") return null;
  const count = Number(digits);
  return count >= min ? count : null;
};
