import { View } from "nsh";
import { MeasurementTool } from "ely/medical";
import { sample } from "../samples/medical";

/** 0883 MeasurementTool: measuring on an image: two points set on a pad laid over it, which point the pad moves, the distance between them in millimetres, and a key to keep the measure. */
export function Demo() {
  return (
    <View class="gap-6">
      <MeasurementTool src={sample.photos[2]} span={240} />
      <MeasurementTool src={sample.photos[3]} span={120} variant="scope" size="large" />
    </View>
  );
}
