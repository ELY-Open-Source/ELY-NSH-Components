import { View } from "nsh";
import { ForecastErrorChart } from "ely/energy";
import { sample } from "../samples/energy";

/** 2368 ForecastErrorChart: forecast error: the mean absolute error, its percentage and the bias, and the forecast against the outturn interval by interval. */
export function Demo() {
  return (
    <View class="gap-6">
      <ForecastErrorChart scores={sample.error_scores} ticks={sample.hours} forecast={[410, 520, 640, 700, 660, 540, 420]} outturn={[402, 548, 612, 722, 640, 551, 398]} />
      <ForecastErrorChart scores={sample.error_scores} ticks={sample.hours} forecast={[410, 520, 640, 700, 660, 540, 420]} outturn={[440, 590, 700, 760, 720, 600, 450]} variant="strip" />
    </View>
  );
}
