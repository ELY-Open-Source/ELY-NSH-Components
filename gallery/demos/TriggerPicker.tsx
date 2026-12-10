import { View } from "nsh";
import { TriggerPicker } from "ely/home";

/** 1578 TriggerPicker: what starts an automation: time, the sun, where people are, a device or a sensor, each with a line on it, and a key to go on. */
export function Demo() {
  return (
    <View class="gap-6">
      <TriggerPicker value={1} />
      <TriggerPicker value={3} variant="card" />
    </View>
  );
}
