import { View } from "nsh";
import { EmergencyStopButton } from "ely/industry";

/** 2200 EmergencyStopButton: the emergency stop: a key held to trip, a lamp while tripped, and a reset once it is safe. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmergencyStopButton name="Line 3 Body" />
      <EmergencyStopButton name="Robot Cell 2" halted variant="signal" />
    </View>
  );
}
