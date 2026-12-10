import { View } from "nsh";
import { AlarmPanel } from "ely/home";

/** 1545 AlarmPanel: the alarm keypad: a lamp for armed, the mode, and the PIN cells; a full PIN asks to apply the mode. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmPanel mode={2} />
      <AlarmPanel mode={0} invalid variant="ink" />
    </View>
  );
}
