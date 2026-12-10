import { View } from "nsh";
import { OpeningHours } from "ely/travel";
import { sample } from "../samples/travel";

/** 1812 OpeningHours: when a place is open: a lamp for open now, each day's hours on leader rules, and today's hours named under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <OpeningHours hours={sample.week_hours} today={2} open />
      <OpeningHours hours={sample.week_hours} today={6} variant="cells" />
    </View>
  );
}
