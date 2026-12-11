import { View } from "nsh";
import { ScoreMatrix } from "ely/ai";
import { sample } from "../samples/ai";

/** 2590 ScoreMatrix: scores of models across evals: a heading, then a model by eval table shaded by score with totals. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScoreMatrix models={sample.pg_models} evals={sample.matrix_evals} values={[[81, 77, 90, 68], [74, 80, 85, 71]]} />
      <ScoreMatrix models={sample.pg_models} evals={sample.matrix_evals} values={[[81, 77, 90, 68], [74, 80, 85, 71]]} variant="plain" />
    </View>
  );
}
