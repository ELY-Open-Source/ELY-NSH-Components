import { View } from "nsh";
import { RedirectDeliveryForm } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0791 RedirectDeliveryForm: sending a parcel elsewhere: a new address, a locker, a neighbour or holding it at the depot, each opening the fields it needs, then redirected. */
export function Demo() {
  return (
    <View class="gap-6">
      <RedirectDeliveryForm countries={sample.countries} lockers={sample.lockers} />
      <RedirectDeliveryForm countries={sample.countries} lockers={sample.lockers} variant="card" />
    </View>
  );
}
