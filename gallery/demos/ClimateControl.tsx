import { View } from "nsh";
import { ClimateControl } from "ely/car";

/** 1672 ClimateControl: the cabin climate: the driver's and passenger's temperature to step, the fan speed on a click knob, and where the air goes. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClimateControl temps={[21, 22.5]} fan={2} airflow={0} />
      <ClimateControl temps={[19, 19]} fan={4} airflow={2} variant="inverse" />
    </View>
  );
}
