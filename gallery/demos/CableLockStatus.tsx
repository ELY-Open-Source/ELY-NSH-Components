import { View } from "nsh";
import { CableLockStatus } from "ely/car";

/** 1698 CableLockStatus: the charge cable lock: whether it is locked, a switch to keep it locked after charging, and a key held to release it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CableLockStatus checked keep={0} />
      <CableLockStatus keep={1} variant="solid" />
    </View>
  );
}
