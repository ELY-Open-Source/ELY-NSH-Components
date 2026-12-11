import { View } from "nsh";
import { HotspotMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2504 HotspotMap: crime hotspots: the offence to show, offences by area and weekday in a heat grid, and the three busiest areas. */
export function Demo() {
  return (
    <View class="gap-6">
      <HotspotMap offences={sample.offences} offence={0} areas={sample.districts} counts={sample.hotspot_counts} />
      <HotspotMap offences={sample.offences} offence={1} areas={sample.districts} counts={sample.hotspot_counts} variant="dots" />
    </View>
  );
}
