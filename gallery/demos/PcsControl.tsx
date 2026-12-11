import { View } from "nsh";
import { PcsControl } from "ely/energy";

/** 2342 PcsControl: the power conversion system: a power key, its grid mode, the active and reactive power to hold, and a key to apply them. */
export function Demo() {
  return (
    <View class="gap-6">
      <PcsControl running={true} mode={0} active={-800} reactive={120} />
      <PcsControl mode={1} active={1500} reactive={0} variant="ink" />
    </View>
  );
}
