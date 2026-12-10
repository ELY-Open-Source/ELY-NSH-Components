import { View } from "nsh";
import { SolarProduction } from "ely/home";
import { sample } from "../samples/home";

/** 1561 SolarProduction: the solar panels: the output now against yesterday with today's trace, and the output each hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <SolarProduction value="3.2 kW" delta="+12%" trend={sample.solar_trend} hours={sample.solar_hours} output={sample.solar_output} />
      <SolarProduction value="0.4 kW" delta="-61%" trend={sample.solar_trend} hours={sample.solar_hours} output={sample.solar_output} variant="ink" />
    </View>
  );
}
