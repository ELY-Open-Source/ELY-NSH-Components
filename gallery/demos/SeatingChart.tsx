import { View } from "nsh";
import { SeatingChart } from "ely/education";
import { sample } from "../samples/education";

/** 0957 SeatingChart: the room from above: the front marked, every desk in rows with the student sitting there or empty, the chosen desk lit, and a key to clear it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatingChart seats={sample.seats} columns={4} />
      <SeatingChart seats={sample.seats} columns={4} variant="ink" />
    </View>
  );
}
