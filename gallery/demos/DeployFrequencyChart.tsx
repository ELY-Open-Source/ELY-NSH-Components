import { View } from "nsh";
import { DeployFrequencyChart } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1196 DeployFrequencyChart: how often each environment ships: the deploys per day on average with the change from the previous period, and the weekly deploys per environment as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeployFrequencyChart weeks={sample.weeks} environments={sample.environments} counts={sample.deploy_counts} previous={1.8} />
      <DeployFrequencyChart weeks={sample.weeks} environments={sample.environments} counts={sample.deploy_counts} previous={1.8} variant="stacked" />
    </View>
  );
}
