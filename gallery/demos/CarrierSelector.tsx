import { View } from "nsh";
import { CarrierSelector } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0768 CarrierSelector: choosing the carrier for a load: each as a card with price and transit, the chosen one's on-time score as bars, booked with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarrierSelector carriers={sample.carriers} offers={sample.carrier_offers} scores={[4, 5, 3]} />
      <CarrierSelector carriers={sample.carriers} offers={sample.carrier_offers} scores={[4, 5, 3]} variant="card" />
    </View>
  );
}
