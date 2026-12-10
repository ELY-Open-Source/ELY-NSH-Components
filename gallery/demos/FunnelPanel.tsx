import { View } from "nsh";
import { FunnelPanel } from "ely/saas";
import { sample } from "../samples/saas";

/** 1080 FunnelPanel: a conversion funnel on a panel: the stages narrowing with their counts, the overall rate in the header, and the rate from each stage to the next listed below, split by segment. */
export function Demo() {
  return (
    <View class="gap-6">
      <FunnelPanel stages={sample.funnel_stages} values={sample.funnel_values} unit={sample.funnel_unit} />
      <FunnelPanel stages={sample.funnel_stages} values={sample.funnel_values} unit={sample.funnel_unit} variant="steps" />
    </View>
  );
}
