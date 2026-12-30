import { useEffect, useRef, useState } from "react";
import { switchIme } from "../../../repositories/ImeRepository";
import { parseCount, toDigits } from "../logic/numberInput";

interface NumberInputProps {
  id: string;
  /** 現在の値 (アイテムが未選択なら null) */
  value: number | null;
  /** 最小値 */
  min: number;
  title?: string;
  /** 値が変わったときの処理. 空・最小値未満の間は、編集を始める前の値を渡す */
  onChange: (value: number) => void;
}

/**
 * 数字だけを入力できるテキスト入力. フォーカス中は日本語入力 (IME) を無効にする.
 * type="number" は全部消して打ち直す操作がしづらいため、通常のテキスト入力を使う.
 */
export const NumberInput = (props: NumberInputProps) => {
  const { id, value, min, title, onChange } = props;
  // 入力途中の文字列 (空も許す). 編集中でなければ null にして value を表示する
  const [draft, setDraft] = useState<string | null>(null);
  // 編集を始める前の値. 空などの無効な入力のときに戻す
  const initialValueRef = useRef<number | null>(value);

  const isFocusedRef = useRef(false);

  useEffect(() => {
    // 別のアプリへ切り替えたときは onBlur が呼ばれないため、ウィンドウのフォーカスも見る
    const handleWindowBlur = () => {
      if (isFocusedRef.current) switchIme(true);
    };
    const handleWindowFocus = () => {
      if (isFocusedRef.current) switchIme(false);
    };
    window.addEventListener("blur", handleWindowBlur);
    window.addEventListener("focus", handleWindowFocus);
    // フォーカスされたまま画面から消えたときも onBlur が呼ばれないため、ここで元に戻す
    return () => {
      window.removeEventListener("blur", handleWindowBlur);
      window.removeEventListener("focus", handleWindowFocus);
      if (isFocusedRef.current) switchIme(true);
    };
  }, []);

  /** 入力を数字だけにして表示し、値を反映する. */
  const applyText = (text: string) => {
    const digits = toDigits(text);
    setDraft(digits);
    const nextValue = parseCount(digits, min) ?? initialValueRef.current;
    if (nextValue !== null) {
      onChange(nextValue);
    }
  };

  return (
    <input
      id={id}
      type="text"
      inputMode="numeric"
      autoComplete="off"
      title={title}
      value={draft ?? value ?? ""}
      onFocus={() => {
        initialValueRef.current = value;
        isFocusedRef.current = true;
        switchIme(false);
      }}
      onChange={(e) => {
        // 日本語入力の変換中に書き換えると文字が重複するため、確定するまで加工しない
        if ((e.nativeEvent as InputEvent).isComposing) {
          setDraft(e.target.value);
          return;
        }
        applyText(e.target.value);
      }}
      onCompositionEnd={(e) => applyText(e.currentTarget.value)}
      onBlur={() => {
        setDraft(null);
        isFocusedRef.current = false;
        switchIme(true);
      }}
      className="w-12 text-center text-xs py-1.5 font-medium bg-transparent focus:outline-none"
    />
  );
};
