import { View } from "nsh";
import { PeakDemandAlert } from "ely/home";

/** 1575 PeakDemandAlert: the home is near its peak power limit: a warning with the draw now, a key to shed loads, and how close it is as a row of lamps. */
export function Demo() {
  return (
    <View class="gap-6">
      <PeakDemandAlert draw="8.6 of 10 kW" share={0.86} />
      <PeakDemandAlert draw="9.8 of 10 kW" share={0.98} variant="danger" />
    </View>
  );
}
