import { View } from "nsh";
import { EvalRunTable } from "ely/ai";
import { sample } from "../samples/ai";

/** 2589 EvalRunTable: the runs of an eval: the latest score with its change and trend, then each run with its model, score, pass rate and date. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvalRunTable score="0.84" delta="+0.03" trend={[0.76, 0.79, 0.81, 0.84]} rows={sample.eval_rows} />
      <EvalRunTable score="0.79" delta="-0.02" trend={[0.82, 0.81, 0.79]} rows={sample.eval_rows} variant="ink" />
    </View>
  );
}
