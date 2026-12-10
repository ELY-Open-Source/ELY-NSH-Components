import { View } from "nsh";
import { TripComputer } from "ely/car";

/** 1625 TripComputer: the trip computer on a two-line LCD: distance and time, then average speed and use, a page at a time, and a key to reset the trip. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripComputer distance={42.5} minutes={65} speed={39} usage={16.2} />
      <TripComputer distance={312} minutes={214} speed={87} usage={6.4} variant="reflective" />
    </View>
  );
}
