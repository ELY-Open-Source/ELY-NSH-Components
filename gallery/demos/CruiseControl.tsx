import { View } from "nsh";
import { CruiseControl } from "ely/car";

/** 1624 CruiseControl: cruise control: a power key, the set speed to step, and the gap to the car ahead. */
export function Demo() {
  return (
    <View class="gap-6">
      <CruiseControl running speed={110} gap={1} />
      <CruiseControl speed={80} gap={2} variant="solid" />
    </View>
  );
}
