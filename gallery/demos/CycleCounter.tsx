import { View } from "nsh";
import { CycleCounter } from "ely/energy";

/** 2344 CycleCounter: battery cycles: the full cycles so far on a counter, how much of the warranted cycles they use, and cycles each day. */
export function Demo() {
  return (
    <View class="gap-6">
      <CycleCounter cycles={1460} limit={6000} daily={[1.1, 0.9, 1.4, 1.2, 1.0, 1.3, 0.8]} />
      <CycleCounter cycles={5210} limit={6000} daily={[1.6, 1.8, 1.7, 1.5, 1.9, 1.6, 1.7]} variant="ink" />
    </View>
  );
}
