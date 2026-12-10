import { View } from "nsh";
import { ModelPrediction } from "ely/industry";
import { sample } from "../samples/industry";

/** 2292 ModelPrediction: a model's prediction: the measured value, the forecast and its band over the coming hours, and the model's mean error. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModelPrediction ticks={sample.hours} actual={[41, 42, 42.5]} forecast={[41, 42, 42.5, 43.4, 44, 44.2]} band={sample.forecast_band} error={2.4} />
      <ModelPrediction ticks={sample.hours} actual={[38, 37.2, 36.9]} forecast={[38, 37.2, 36.9, 36.1, 35.8, 35.4]} band={sample.forecast_band} error={5.8} variant="area" />
    </View>
  );
}
