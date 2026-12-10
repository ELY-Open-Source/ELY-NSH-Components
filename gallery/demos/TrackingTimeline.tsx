import { View } from "nsh";
import { TrackingTimeline } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0706 TrackingTimeline: every scan of a parcel on a rail, newest last, each with its place; a chip narrows it to the exceptions. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackingTimeline events={sample.scans} times={sample.scan_times} places={sample.scan_places} exceptions={[3]} />
      <TrackingTimeline events={sample.scans} times={sample.scan_times} places={sample.scan_places} exceptions={[3]} variant="ledger" />
    </View>
  );
}
