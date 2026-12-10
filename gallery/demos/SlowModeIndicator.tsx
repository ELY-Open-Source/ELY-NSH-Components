import { View } from "nsh";
import { SlowModeIndicator } from "ely/social";

/** 1918 SlowModeIndicator: slow mode in a channel: its lamp, how often one may post, a ring that drains until the next message is allowed, and a key that says why. */
export function Demo() {
  return (
    <View class="gap-6">
      <SlowModeIndicator interval={30} remaining={12} />
      <SlowModeIndicator interval={120} remaining={0} variant="segments" />
    </View>
  );
}
