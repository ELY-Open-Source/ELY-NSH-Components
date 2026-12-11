import { View } from "nsh";
import { CapacityAuction } from "ely/energy";

/** 2374 CapacityAuction: a capacity auction: the round, the clearing price so far, the time left in the round, and an offer to submit. */
export function Demo() {
  return (
    <View class="gap-6">
      <CapacityAuction round={1} price="48.20" closes={1765371600000} offer={240} />
      <CapacityAuction round={3} price="61.75" closes={1765375200000} offer={180} variant="numbered" />
    </View>
  );
}
