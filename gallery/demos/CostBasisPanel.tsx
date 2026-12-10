import { View } from "nsh";
import { CostBasisPanel } from "ely/finance";

/** 0405 CostBasisPanel: average cost against the last price on one slider rail, the method picked and the per-share and total basis listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <CostBasisPanel cost={151.22} last={189.34} qty={120} />
      <CostBasisPanel cost={201.5} last={189.34} qty={40} value={1} variant="inset" />
    </View>
  );
}
