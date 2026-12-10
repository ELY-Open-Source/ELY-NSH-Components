import { View } from "nsh";
import { HelmetReminder } from "ely/travel";

/** 1785 HelmetReminder: a reminder to wear a helmet: a beacon on the start key with why, and a box to say one is on. */
export function Demo() {
  return (
    <View class="gap-6">
      <HelmetReminder />
      <HelmetReminder checked variant="ink" />
    </View>
  );
}
