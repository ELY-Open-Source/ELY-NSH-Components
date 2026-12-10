import { View } from "nsh";
import { RecordTimer } from "ely/video";

/** 1455 RecordTimer: the recording clock: the time running, a REC lamp while recording, and the time left on the card. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecordTimer seconds={754} left="1 h 12 min" running />
      <RecordTimer seconds={0} left="3 h 40 min" variant="lcd" />
    </View>
  );
}
