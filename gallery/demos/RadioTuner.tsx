import { View } from "nsh";
import { RadioTuner } from "ely/car";

/** 1654 RadioTuner: the FM tuner: the frequency in segments, a dial to tune, and keys to seek down or up to the next station. */
export function Demo() {
  return (
    <View class="gap-6">
      <RadioTuner frequency={97.3} />
      <RadioTuner frequency={101.1} variant="lcd" />
    </View>
  );
}
