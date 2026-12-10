import { View } from "nsh";
import { DelayAction } from "ely/home";

/** 1585 DelayAction: a wait between steps: hours, minutes and seconds on wheels, with the wait read back. */
export function Demo() {
  return (
    <View class="gap-6">
      <DelayAction values={[0, 5, 30]} />
      <DelayAction values={[1, 0, 0]} variant="flat" />
    </View>
  );
}
