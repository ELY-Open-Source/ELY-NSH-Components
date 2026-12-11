import { View } from "nsh";
import { AncillaryServices } from "ely/energy";
import { sample } from "../samples/energy";

/** 2348 AncillaryServices: grid services: revenue from services this month, and each service to enrol in with its capacity and price. */
export function Demo() {
  return (
    <View class="gap-6">
      <AncillaryServices revenue="$48,200" services={sample.services} offers={sample.service_offers} enrolled={["FCR", "aFRR"]} />
      <AncillaryServices revenue="$12,900" services={sample.services} offers={sample.service_offers} enrolled={[]} variant="card" />
    </View>
  );
}
