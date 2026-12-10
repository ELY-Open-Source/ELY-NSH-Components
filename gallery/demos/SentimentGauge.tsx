import { View } from "nsh";
import { SentimentGauge } from "ely/finance";

/** 0435 SentimentGauge: market sentiment from extreme fear to extreme greed on a swinging needle, its reading named and its last month drawn beside. */
export function Demo() {
  return (
    <View class="gap-6">
      <SentimentGauge value={72} history={[44, 48, 51, 57, 55, 61, 66, 70, 72]} />
      <SentimentGauge value={18} history={[40, 36, 31, 28, 22, 19, 18]} variant="ink" size="small" />
    </View>
  );
}
