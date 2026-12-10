import { View } from "nsh";
import { QuestionEssay } from "ely/education";
import { sample } from "../samples/education";

/** 0976 QuestionEssay: a written answer: the question, a box that grows as the answer is written, the word count against the asked range, and keys to save a draft or hand it in once it is long enough. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionEssay progress={sample.q_progress[5]} question={sample.essay_question} value={sample.essay_draft} least={150} most={300} />
      <QuestionEssay progress={sample.q_progress[6]} question={sample.essay_question} value="" least={150} most={300} variant="fixed" />
    </View>
  );
}
