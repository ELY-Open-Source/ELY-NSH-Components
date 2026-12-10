import { View } from "nsh";
import { WaterTreatment } from "ely/industry";
import { sample } from "../samples/industry";

/** 2284 WaterTreatment: the water treatment train: the stage the water is at, the readings for pH, turbidity and chlorine, and turbidity over the shift. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaterTreatment stage={2} readings={sample.water_readings} ticks={sample.hours} turbidity={[0.6, 0.5, 0.5, 0.4, 0.4, 0.3]} />
      <WaterTreatment stage={4} readings={sample.water_readings} ticks={sample.hours} turbidity={[0.4, 0.4, 0.9, 1.2, 0.7, 0.5]} variant="numbered" />
    </View>
  );
}
