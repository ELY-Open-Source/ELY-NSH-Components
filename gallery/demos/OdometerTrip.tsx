import { View } from "nsh";
import { OdometerTrip } from "ely/car";

/** 1626 OdometerTrip: the odometer total, and trip A or B on rolling wheels with a reset. */
export function Demo() {
  return (
    <View class="gap-6">
      <OdometerTrip total={48213} trips={[128, 2041]} trip={0} />
      <OdometerTrip total={1290} trips={[12, 640]} trip={1} variant="ink" />
    </View>
  );
}
