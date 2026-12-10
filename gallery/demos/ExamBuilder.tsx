import { View } from "nsh";
import { ExamBuilder } from "ely/education";
import { sample } from "../samples/education";

/** 0993 ExamBuilder: putting a test together: the bank on the left and the test on the right with keys to move questions across, the test's question count, points and minutes, and a key that publishes it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExamBuilder title={sample.exam_title} questions={sample.bank_questions} points={sample.bank_points} chosen={sample.bank_questions.slice(0, 3)} />
      <ExamBuilder title={sample.exam_title} questions={sample.bank_questions} points={sample.bank_points} chosen={[]} variant="ink" />
    </View>
  );
}
