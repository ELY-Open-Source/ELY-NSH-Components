import { View } from "nsh";
import { SuspensionHeight } from "ely/car";

/** 1684 SuspensionHeight: the ride height: a stepped slider from low to high, the ground clearance in millimetres, and a switch to lower it at speed. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuspensionHeight height={2} clearance={165} checked />
      <SuspensionHeight height={4} clearance={205} variant="frame" />
    </View>
  );
}
