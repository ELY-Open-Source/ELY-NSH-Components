import { View } from "nsh";
import { TrafficFlowMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2470 TrafficFlowMap: the traffic flow map: the road detectors plotted by speed band, sized by speed or by volume, with the bands in a legend. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrafficFlowMap points={sample.detector_points} speeds={[52, 34, 18, 61, 12, 44]} volumes={[900, 1400, 1800, 600, 2100, 1100]} />
      <TrafficFlowMap points={sample.detector_points} speeds={[52, 34, 18, 61, 12, 44]} volumes={[900, 1400, 1800, 600, 2100, 1100]} variant="bubble" />
    </View>
  );
}
