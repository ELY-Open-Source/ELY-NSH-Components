import { View } from "nsh";
import { DemandResponseEvent } from "ely/energy";
import { sample } from "../samples/energy";

/** 2314 DemandResponseEvent: a demand response event: its window, the load shed so far against the target, the shed at each site, and a switch to take part. */
export function Demo() {
  return (
    <View class="gap-6">
      <DemandResponseEvent title={sample.dr_title} window={sample.dr_window} target={1200} sites={sample.sites} shed={[310, 240, 180, 95]} checked={true} />
      <DemandResponseEvent title={sample.dr_title} window={sample.dr_window} target={1200} sites={sample.sites} shed={[120, 60, 0, 40]} variant="ink" />
    </View>
  );
}
