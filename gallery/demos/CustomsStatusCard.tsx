import { View } from "nsh";
import { CustomsStatusCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0711 CustomsStatusCard: a parcel through customs as stops, the declaration's facts, the hold reason when it is held, and the duty to pay with a working key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomsStatusCard stage={2} hold={sample.customs_hold} details={sample.declaration} duty={42.5} currency="USD" />
      <CustomsStatusCard stage={3} hold="" details={sample.declaration} duty={0} currency="USD" variant="numbered" />
    </View>
  );
}
