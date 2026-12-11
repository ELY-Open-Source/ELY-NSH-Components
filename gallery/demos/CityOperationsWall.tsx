import { View } from "nsh";
import { CityOperationsWall } from "ely/gov";
import { sample } from "../samples/gov";

/** 2432 CityOperationsWall: the city operations wall: the headline readings in a strip, a trend of today's events, and the latest alerts in a log. */
export function Demo() {
  return (
    <View class="gap-6">
      <CityOperationsWall items={sample.wall_items} values={sample.wall_values} trend={[12, 18, 31, 44, 39, 52, 47]} hours={sample.hours} alerts={sample.wall_alerts} />
      <CityOperationsWall items={sample.wall_items} values={sample.wall_values} trend={[12, 18, 31, 44, 39, 52, 47]} hours={sample.hours} alerts={sample.wall_alerts} variant="ink" />
    </View>
  );
}
