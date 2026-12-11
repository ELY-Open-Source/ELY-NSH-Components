import { View } from "nsh";
import { StringCurrent } from "ely/energy";
import { sample } from "../samples/energy";

/** 2320 StringCurrent: string currents in a combiner box: each string's current against what it should carry, and the strings running low. */
export function Demo() {
  return (
    <View class="gap-6">
      <StringCurrent strings={sample.strings} current={[9.2, 9.0, 8.9, 5.1, 9.1, 8.8]} expected={[9.1, 9.1, 9.1, 9.1, 9.1, 9.1]} />
      <StringCurrent strings={sample.strings} current={[9.2, 9.0, 8.9, 9.0, 3.4, 8.8]} expected={[9.1, 9.1, 9.1, 9.1, 9.1, 9.1]} variant="index" />
    </View>
  );
}
