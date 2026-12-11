import { View } from "nsh";
import { PopulationHeatmap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2435 PopulationHeatmap: where people are through the day: districts by hour in a heat grid, switched between weekday and weekend. */
export function Demo() {
  return (
    <View class="gap-6">
      <PopulationHeatmap districts={sample.districts} hours={sample.hours} values={sample.population_grid} day={0} />
      <PopulationHeatmap districts={sample.districts} hours={sample.hours} values={sample.population_grid} day={1} variant="dots" />
    </View>
  );
}
