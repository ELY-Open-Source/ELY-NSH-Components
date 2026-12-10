import { View } from "nsh";
import { FuelCostPanel } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0772 FuelCostPanel: what fuel costs the fleet: the total for the period picked on a segment, cost per kilometre with its trend, and each vehicle's spend as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <FuelCostPanel vehicles={sample.vehicles} spend={sample.fuel_spend} perKm={sample.fuel_per_km} trend={sample.fuel_trend} currency="EUR" />
      <FuelCostPanel vehicles={sample.vehicles} spend={sample.fuel_spend} perKm={sample.fuel_per_km} trend={sample.fuel_trend} currency="EUR" variant="ink" />
    </View>
  );
}
