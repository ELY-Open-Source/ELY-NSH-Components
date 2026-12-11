import { View } from "nsh";
import { IncidentDetection } from "ely/gov";
import { sample } from "../samples/gov";

/** 2474 IncidentDetection: reviewing what the road cameras detected: one detection at a time with its still and details, confirmed or dismissed, then the next. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentDetection stills={sample.detection_stills} kinds={sample.detections} places={sample.detection_places} times={sample.detection_times} confidence={[91, 77, 64]} />
      <IncidentDetection stills={sample.detection_stills} kinds={sample.detections} places={sample.detection_places} times={sample.detection_times} confidence={[91, 77, 64]} variant="plate" />
    </View>
  );
}
