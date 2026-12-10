import { View } from "nsh";
import { CarbonOffset } from "ely/travel";
import { sample } from "../samples/travel";

/** 1842 CarbonOffset: offsetting the trip's carbon: its tonnes on a gauge, the projects to fund as cards with their price, and a key to pay that spins while it pays. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarbonOffset tonnes={1.4} projects={sample.offset_projects} prices={sample.offset_prices} />
      <CarbonOffset tonnes={3.2} projects={sample.offset_projects} prices={sample.offset_prices} variant="meter" />
    </View>
  );
}
