import { View } from "nsh";
import { SamplingPlan } from "ely/industry";

/** 2246 SamplingPlan: an acceptance sampling plan: the lot size, the inspection level and AQL to choose, and the sample size with the accept and reject numbers they give. */
export function Demo() {
  return (
    <View class="gap-6">
      <SamplingPlan lot={1200} sample={80} accept={2} reject={3} level={1} aql={3} />
      <SamplingPlan lot={300} sample={50} accept={1} reject={2} level={2} aql={2} variant="ink" />
    </View>
  );
}
