import { View } from "nsh";
import { QuestionBank } from "ely/education";
import { sample } from "../samples/education";

/** 0992 QuestionBank: a teacher's stock of questions: a search, chips for question type, the questions with their type and difficulty to tick, and a key that adds the ticked ones to a test. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionBank questions={sample.bank_questions} kinds={sample.bank_kinds} levels={sample.bank_levels} />
      <QuestionBank questions={sample.bank_questions} kinds={sample.bank_kinds} levels={sample.bank_levels} variant="card" />
    </View>
  );
}
