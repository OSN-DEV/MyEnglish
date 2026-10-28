import type { Question } from "../types/Question";

/**
 * 問題一覧を返却する.
 * バックエンド (Tauri コマンド) の実装が完了するまではダミーを返す.
 */
export const getQuestions = (): Question[] => {
  return getQuestionsDummyProc();
};

/**
 * ダミーの問題一覧を返却する.
 */
const getQuestionsDummyProc = (): Question[] => {
  return [
    {
      no: 1,
      title1: "Chapter1",
      title2: "AAA",
      title3: "BBB",
      askedCount: 3,
      english: `This is a pen.`,
      japanese: `これはペンです。`,
      memo: ``,
      isHidden: false
    },
    {
      no: 2,
      title1: "Chapter1",
      title2: "AAA",
      title3: "",
      askedCount: 3,
      english: `That is an apple.`,
      japanese: `あれはりんごです。`,
      memo: ``,
      isHidden: true
    },
    {
      no: 3,
      title1: "Chapter1",
      title2: "AAA",
      title3: "",
      askedCount: 3,
      english: `I go to school.`,
      japanese: `私は学校に行きます。`,
      memo: ``,
      isHidden: false
    },
  ];
};
