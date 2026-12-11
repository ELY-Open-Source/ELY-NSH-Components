import { View } from "nsh";
import { CommunitySolar } from "ely/energy";
import { sample } from "../samples/energy";

/** 2390 CommunitySolar: a community solar share: the project, the share of it subscribed, credits this year, and a key to manage the subscription. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommunitySolar project={sample.solar_project} location={sample.solar_location} share={2.5} figures={sample.solar_figures} />
      <CommunitySolar project={sample.solar_project} location={sample.solar_location} share={6} figures={sample.solar_figures} variant="rail" />
    </View>
  );
}
