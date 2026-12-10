import { View } from "nsh";
import { AutoGradeResult } from "ely/education";
import { sample } from "../samples/education";

/** 0984 AutoGradeResult: what the auto-marker found: the share of tests passed, each test with what it expected and got, the marker's log, and a key to run it again. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutoGradeResult rows={sample.test_rows} passed={3} log={sample.test_log} />
      <AutoGradeResult rows={sample.test_rows} passed={3} log={sample.test_log} variant="bare" />
    </View>
  );
}
