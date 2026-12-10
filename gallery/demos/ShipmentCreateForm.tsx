import { View } from "nsh";
import { ShipmentCreateForm } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0703 ShipmentCreateForm: a new shipment in sections: who sends it, who gets it, the parcel's weight in a unit that cycles and the service, created with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShipmentCreateForm countries={sample.countries} services={sample.services} hints={sample.service_hints} />
      <ShipmentCreateForm countries={sample.countries} services={sample.services} hints={sample.service_hints} variant="card" />
    </View>
  );
}
