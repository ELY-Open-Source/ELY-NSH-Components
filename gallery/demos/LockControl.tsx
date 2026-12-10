import { View } from "nsh";
import { LockControl } from "ely/home";

/** 1510 LockControl: a door lock: a lamp for locked, the battery, and a key held down to lock or unlock. */
export function Demo() {
  return (
    <View class="gap-6">
      <LockControl name="Front door" checked battery={0.8} />
      <LockControl name="Back door" battery={0.15} variant="bar" />
    </View>
  );
}
