import { View } from "nsh";
import { HumidityGauge } from "ely/home";

/** 1567 HumidityGauge: the humidity in a room on a gauge, with whether it is too dry, comfortable or too damp. */
export function Demo() {
  return (
    <View class="gap-6">
      <HumidityGauge room="Lounge" value={46} />
      <HumidityGauge room="Bathroom" value={72} variant="meter" />
    </View>
  );
}
