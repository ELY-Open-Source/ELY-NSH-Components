import { View } from "nsh";
import { GenerationForecast } from "ely/energy";
import { sample } from "../samples/energy";

/** 2329 GenerationForecast: the generation forecast: the horizon to show, and the P90, P50 and P10 forecasts across it. */
export function Demo() {
  return (
    <View class="gap-6">
      <GenerationForecast ticks={sample.hours} values={sample.gen_forecast} />
      <GenerationForecast ticks={sample.hours} values={sample.gen_forecast} horizon={1} variant="area" />
    </View>
  );
}
