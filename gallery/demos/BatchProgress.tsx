import { View } from "nsh";
import { BatchProgress } from "ely/industry";
import { sample } from "../samples/industry";

/** 2202 BatchProgress: a batch on its way: the batch number, its phases with the current one, the share done, and the time left. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatchProgress batch="B-24-118" phases={sample.phases} phase={2} progress={46} minutes={37} />
      <BatchProgress batch="B-24-119" phases={sample.phases} phase={0} progress={4} minutes={128} variant="numbered" />
    </View>
  );
}
