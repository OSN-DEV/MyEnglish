import { invoke } from "@tauri-apps/api/core";
import type { Question } from "../types/Question";
import type { Item } from "../types/Item";

/**
 * 出題対象の問題を、出題順に並べた全件で返却する.
 * 出題数での切り詰めは呼び出し側で行う (features/question/logic/session.ts)
 */
export const getQuestions = (item: Item): Promise<Question[]> => {
  return invoke<Question[]>("get_questions", {item});
};


// デバッグ用途で使う可能性があるのでコードの削除は行わない
/**
 * ダミーの問題一覧を返却する.
 */
// const getQuestionsDummyProc = (): Question[] => {
//   return [
//     {
//       no: 1,
//       title1: "Chapter1",
//       title2: "AAA",
//       title3: "BBB",
//       askedCount: 3,
//       english: `This is a pen.`,
//       japanese: `これはペンです。`,
//       memo: ``,
//       isHidden: false
//     },
//     {
//       no: 2,
//       title1: "Chapter1",
//       title2: "AAA",
//       title3: "",
//       askedCount: 3,
//       english: `That is an apple.`,
//       japanese: `あれはりんごです。`,
//       memo: ``,
//       isHidden: true
//     },
//     {
//       no: 3,
//       title1: "Chapter1",
//       title2: "AAA",
//       title3: "",
//       askedCount: 3,
//       english: `I go to school.`,
//       japanese: `私は学校に行きます。`,
//       memo: ``,
//       isHidden: false
//     },
//   ];
// };
