import { View } from "nsh";
import { SunriseSunset } from "ely/home";
import { sample } from "../samples/home";

/** 1582 SunriseSunset: run at sunrise or sunset, a number of minutes before or after, with today's times below. */
export function Demo() {
  return (
    <View class="gap-6">
      <SunriseSunset sun={1} offset={-15} times={sample.sun_times} />
      <SunriseSunset sun={0} offset={30} times={sample.sun_times} variant="cells" />
    </View>
  );
}
