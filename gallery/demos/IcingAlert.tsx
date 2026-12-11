import { View } from "nsh";
import { IcingAlert } from "ely/energy";
import { sample } from "../samples/energy";

/** 2332 IcingAlert: ice on the blades: an alert with a key to start de-icing, and each iced turbine with its blade temperature. */
export function Demo() {
  return (
    <View class="gap-6">
      <IcingAlert turbines={sample.iced_turbines} temperatures={sample.blade_temps} />
      <IcingAlert turbines={sample.iced_turbines} temperatures={sample.blade_temps} variant="danger" />
    </View>
  );
}
