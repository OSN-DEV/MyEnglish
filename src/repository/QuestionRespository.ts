import { QuestionData } from "../types/QuestonData";

export const getQuestions = (): QuestionData[] => {
  return getQuestionsDummyProc();
};

const getQuestionsDummyProc = (): QuestionData[] => {
  return [
    {
      no: 1,
      title1: "Chapter1",
      title2: "AAA",
      title3: "BBB",
      playCount: 3,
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
      playCount: 3,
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
      playCount: 3,
      english: `I go to school.`,
      japanese: `私は学校に行きます。`,
      memo: ``,
      isHidden: false
    },
  ];
};
