import { View } from "nsh";
import { TrialCountdown } from "ely/saas";
import { sample } from "../samples/saas";

/** 1114 TrialCountdown: a free trial running out: the time left in keycaps, a ring of how much of the trial is used, and a card urging an upgrade before it ends. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrialCountdown starts={Date.now() - 864000000} ends={Date.now() + 345600000} plan={sample.plans[2]} />
      <TrialCountdown starts={Date.now() - 1123200000} ends={Date.now() + 86400000} plan={sample.plans[1]} variant="inline" />
    </View>
  );
}
