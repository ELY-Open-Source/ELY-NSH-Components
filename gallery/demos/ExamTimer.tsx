import { View } from "nsh";
import { ExamTimer } from "ely/education";

/** 0978 ExamTimer: the clock on a timed test: the time left in keycaps, the share of time used on a lamp bar, a warning once five minutes remain, and a note that the test hands itself in at zero. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExamTimer starts={Date.now() - 1800000} ends={Date.now() + 1800000} />
      <ExamTimer starts={Date.now() - 3300000} ends={Date.now() + 240000} variant="inline" />
    </View>
  );
}
