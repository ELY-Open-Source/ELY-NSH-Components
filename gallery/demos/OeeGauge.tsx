import { View } from "nsh";
import { OeeGauge } from "ely/industry";

/** 2206 OeeGauge: overall equipment effectiveness: the OEE on a gauge against its target, and availability, performance and quality as the bars that make it. */
export function Demo() {
  return (
    <View class="gap-6">
      <OeeGauge availability={91.2} performance={88.5} quality={98.7} target={85} />
      <OeeGauge availability={76.0} performance={81.4} quality={96.2} target={85} variant="meter" />
    </View>
  );
}
