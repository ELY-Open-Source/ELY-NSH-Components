import { View } from "nsh";
import { DistrictMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2433 DistrictMap: the district map: districts as tabs, every district centre plotted with the chosen one marked, and the chosen district's figures. */
export function Demo() {
  return (
    <View class="gap-6">
      <DistrictMap districts={sample.districts} centres={sample.district_centres} figures={sample.district_figures} />
      <DistrictMap districts={sample.districts} centres={sample.district_centres} figures={sample.district_figures} variant="bubble" />
    </View>
  );
}
