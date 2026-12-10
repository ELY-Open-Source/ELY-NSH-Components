import { View } from "nsh";
import { ChildLock } from "ely/car";

/** 1686 ChildLock: the child locks: a rocker for each rear door, and a switch that locks the rear windows. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChildLock doors={[0, 1]} checked />
      <ChildLock doors={[]} variant="ink" />
    </View>
  );
}
