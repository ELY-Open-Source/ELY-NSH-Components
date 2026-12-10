import { View } from "nsh";
import { ScooterCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1768 ScooterCard: one scooter: its number, the battery in cells, the range and price, a key to ring it and a key to unlock it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScooterCard id={sample.scooter_id} charge={0.72} range={sample.scooter_range} price={sample.scooter_price} />
      <ScooterCard id={sample.scooter_id} charge={0.18} range={sample.scooter_range} price={sample.scooter_price} variant="bar" />
    </View>
  );
}
