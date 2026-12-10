import { View } from "nsh";
import { ScaleControl } from "ely/devtools";

/** 1242 ScaleControl: scaling a service by hand: the replicas running on a seven-segment readout, keys to step the target down or up, the target on a slider between the bounds, and an apply key that spins while it scales. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScaleControl current={3} min={1} max={12} />
      <ScaleControl current={6} min={2} max={20} loading={true} variant="lcd" />
    </View>
  );
}
