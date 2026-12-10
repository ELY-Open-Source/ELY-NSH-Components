import { View } from "nsh";
import { VehicleCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0765 VehicleCard: one vehicle: plate and model, its state as a dot, fuel on a needle, odometer and service figures, and its log opened by a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleCard plate={sample.plates[0]} model={sample.models[0]} state={0} fuel={62} details={sample.vehicle_details} />
      <VehicleCard plate={sample.plates[1]} model={sample.models[1]} state={3} fuel={14} details={sample.vehicle_details} variant="ink" />
    </View>
  );
}
