import { View } from "nsh";
import { DashboardHeader } from "ely/saas";
import { sample } from "../samples/saas";

/** 1064 DashboardHeader: the top of a dashboard: the trail to it, its title, when its data last refreshed, and a share key with more actions behind a chevron. */
export function Demo() {
  return (
    <View class="gap-6">
      <DashboardHeader title={sample.dashboards[0]} path={sample.dash_path} updated="09:40" />
      <DashboardHeader title={sample.dashboards[1]} path={sample.dash_path} updated="08:15" variant="arrow" />
    </View>
  );
}
