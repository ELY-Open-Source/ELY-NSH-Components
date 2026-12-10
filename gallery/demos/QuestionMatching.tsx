import { View } from "nsh";
import { QuestionMatching } from "ely/education";
import { sample } from "../samples/education";

/** 0974 QuestionMatching: pairing two lists: each item on the left with a menu of the right-hand matches, a key that checks the pairs, and the count matched correctly. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionMatching progress={sample.q_progress[3]} prompts={sample.match_prompts} matches={sample.match_options} answers={[2, 0, 3, 1]} />
      <QuestionMatching progress={sample.q_progress[4]} prompts={sample.match_prompts} matches={sample.match_options} answers={[2, 0, 3, 1]} variant="quiet" />
    </View>
  );
}
