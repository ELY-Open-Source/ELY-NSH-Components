import { View } from "nsh";
import { AvailabilityChart } from "ely/energy";
import { sample } from "../samples/energy";

/** 2330 AvailabilityChart: plant availability: the share available this month on a bar of lamps, and the hours available, curtailed and down each day. */
export function Demo() {
  return (
    <View class="gap-6">
      <AvailabilityChart availability={0.974} days={sample.weekdays} hours={sample.availability_hours} />
      <AvailabilityChart availability={0.912} days={sample.weekdays} hours={sample.availability_hours} variant="dot" />
    </View>
  );
}
