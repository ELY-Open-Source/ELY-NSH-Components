import { View } from "nsh";
import { AudiogramChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0888 AudiogramChart: a hearing test: each ear's threshold in decibels across the test frequencies as lines, each ear's average loss, and the hearing band that average falls in. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudiogramChart frequencies={sample.frequencies} right={sample.right_ear} left={sample.left_ear} />
      <AudiogramChart frequencies={sample.frequencies} right={sample.right_ear} left={sample.left_ear} variant="area" />
    </View>
  );
}
