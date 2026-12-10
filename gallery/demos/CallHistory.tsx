import { View } from "nsh";
import { CallHistory } from "ely/social";
import { sample } from "../samples/social";

/** 1934 CallHistory: past calls: all or missed only, each with an in, out or missed mark, the name, when and how long, and a call-back key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallHistory names={sample.people} kinds={[0, 2, 1, 2]} times={sample.call_times} />
      <CallHistory names={sample.people} kinds={[1, 1, 0, 2]} times={sample.call_times} variant="quiet" />
    </View>
  );
}
