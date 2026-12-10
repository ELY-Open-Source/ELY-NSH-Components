import { View } from "nsh";
import { CrossPostTargets } from "ely/media";
import { sample } from "../samples/media";

/** 2031 CrossPostTargets: posting to more places at once: each network as a card with its account and limits, the chosen ones ticked, and the count to post to. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrossPostTargets networks={sample.networks} accounts={sample.network_accounts} limits={sample.network_limits} chosen={sample.networks_chosen} />
      <CrossPostTargets networks={sample.networks} accounts={sample.network_accounts} limits={sample.network_limits} chosen={sample.networks_chosen} variant="list" />
    </View>
  );
}
