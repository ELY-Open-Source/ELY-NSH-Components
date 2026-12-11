import { View } from "nsh";
import { IsolationStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2354 IsolationStatus: insulation resistance: the reading on a dial, a lamp once it falls below the limit, and the past tests with their results. */
export function Demo() {
  return (
    <View class="gap-6">
      <IsolationStatus resistance={6.8} limit={1} tests={sample.iso_tests} times={sample.iso_times} results={sample.iso_results} />
      <IsolationStatus resistance={0.6} limit={1} tests={sample.iso_tests} times={sample.iso_times} results={sample.iso_results} variant="ink" />
    </View>
  );
}
