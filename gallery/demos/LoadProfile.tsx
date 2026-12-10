import { View } from "nsh";
import { LoadProfile } from "ely/industry";
import { sample } from "../samples/industry";

/** 2289 LoadProfile: the site load profile: demand for each hour of each weekday as shaded cells, and the busiest hour named. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadProfile days={sample.weekdays} hours={sample.day_hours} values={sample.load_values} peak={sample.load_peak} />
      <LoadProfile days={sample.weekdays} hours={sample.day_hours} values={sample.load_values} peak={sample.load_peak} variant="dots" />
    </View>
  );
}
