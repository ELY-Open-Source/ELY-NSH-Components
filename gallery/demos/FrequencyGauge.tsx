import { View } from "nsh";
import { FrequencyGauge } from "ely/energy";

/** 2303 FrequencyGauge: grid frequency: a needle around the nominal frequency, the reading to three places, and a lamp while it holds its band. */
export function Demo() {
  return (
    <View class="gap-6">
      <FrequencyGauge hz={49.982} nominal={50} />
      <FrequencyGauge hz={59.91} nominal={60} variant="ink" />
    </View>
  );
}
