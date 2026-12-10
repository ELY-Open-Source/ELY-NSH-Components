import { View } from "nsh";
import { TrackingPanel } from "ely/video";

/** 1415 TrackingPanel: the tracker: keys to track back or on, by a frame or to the end, how far it has tracked, and a lamp while it runs. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackingPanel progress={62} running />
      <TrackingPanel progress={100} variant="cells" />
    </View>
  );
}
