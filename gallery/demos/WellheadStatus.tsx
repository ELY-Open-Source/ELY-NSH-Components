import { View } from "nsh";
import { WellheadStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2394 WellheadStatus: a wellhead: tubing and casing pressure, a lamp for each valve while it is open, the choke to set, and a held key to shut the well in. */
export function Demo() {
  return (
    <View class="gap-6">
      <WellheadStatus well="W-17" pressures={sample.wellhead_pressures} flowing={[0, 1, 2]} choke={3} />
      <WellheadStatus well="W-22" pressures={sample.wellhead_pressures} flowing={[0]} choke={0} variant="inverse" />
    </View>
  );
}
