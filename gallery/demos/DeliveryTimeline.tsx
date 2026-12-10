import { View } from "nsh";
import { DeliveryTimeline } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0650 DeliveryTimeline: every scan of a parcel as a timeline, newest marked now; a scan opens to show where it happened. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryTimeline events={sample.scans} times={sample.scan_times} places={sample.scan_places} />
      <DeliveryTimeline events={sample.scans} times={sample.scan_times} places={sample.scan_places} variant="ledger" />
    </View>
  );
}
