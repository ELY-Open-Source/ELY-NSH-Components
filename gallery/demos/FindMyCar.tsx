import { View } from "nsh";
import { FindMyCar } from "ely/car";
import { sample } from "../samples/car";

/** 1713 FindMyCar: where the car is parked: the level, bay and walk, keys to flash the lights or sound the horn, and a link to walk there. */
export function Demo() {
  return (
    <View class="gap-6">
      <FindMyCar details={sample.parked_details} />
      <FindMyCar details={sample.parked_details} variant="cells" />
    </View>
  );
}
