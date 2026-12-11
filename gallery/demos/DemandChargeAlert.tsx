import { View } from "nsh";
import { DemandChargeAlert } from "ely/energy";

/** 2384 DemandChargeAlert: a demand charge warning: a notice with keys to shed load or dismiss, and demand now on a dial against the peak that sets the charge. */
export function Demo() {
  return (
    <View class="gap-6">
      <DemandChargeAlert time="14:05" demand={92} peak={96} />
      <DemandChargeAlert time="17:40" demand={101} peak={96} variant="row" />
    </View>
  );
}
