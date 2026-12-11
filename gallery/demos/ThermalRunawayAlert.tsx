import { View } from "nsh";
import { ThermalRunawayAlert } from "ely/energy";
import { sample } from "../samples/energy";

/** 2345 ThermalRunawayAlert: a thermal runaway warning: a banner naming the rack, the temperature, its rise and the gas reading, and a held key to isolate the rack. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThermalRunawayAlert rack="Rack 4" details={sample.runaway_details} breached={true} />
      <ThermalRunawayAlert rack="Rack 2" details={sample.runaway_details} variant="confirm" />
    </View>
  );
}
