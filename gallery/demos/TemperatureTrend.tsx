import { View } from "nsh";
import { TemperatureTrend } from "ely/medical";
import { sample } from "../samples/medical";

/** 0919 TemperatureTrend: body temperature: the latest on a dial in Celsius or Fahrenheit, a fever lamp lit from 38 °C, and recent readings as a trace. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemperatureTrend values={sample.temperatures} />
      <TemperatureTrend values={sample.temperatures} variant="ink" size="large" />
    </View>
  );
}
