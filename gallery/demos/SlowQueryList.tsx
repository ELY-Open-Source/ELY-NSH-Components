import { View } from "nsh";
import { SlowQueryList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1230 SlowQueryList: the queries that cost the most: a sort by mean time or by calls, the queries with their mean and calls, and the chosen query's text. */
export function Demo() {
  return (
    <View class="gap-6">
      <SlowQueryList queries={sample.slow_queries} means={sample.slow_means} calls={sample.slow_calls} />
      <SlowQueryList queries={sample.slow_queries} means={sample.slow_means} calls={sample.slow_calls} variant="index" />
    </View>
  );
}
