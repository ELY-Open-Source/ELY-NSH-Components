import { View } from "nsh";
import { ScoreReport } from "ely/education";
import { sample } from "../samples/education";

/** 0982 ScoreReport: a test's result: the score on a gauge, the marks, time taken and rank as figures, the score by topic on a radar, and a key to go over the answers. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScoreReport score={42} max={50} values={sample.score_values} topics={sample.score_topics} marks={sample.score_marks} />
      <ScoreReport score={31} max={50} values={sample.score_values} topics={sample.score_topics} marks={sample.score_marks} variant="meter" />
    </View>
  );
}
