import { View } from "nsh";
import { FeatureFlags } from "ely/saas";
import { sample } from "../samples/saas";

/** 1139 FeatureFlags: switches for features under test: an environment picked, a search, and each flag's switch with what it does and the share of users it reaches. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeatureFlags flags={sample.flags} hints={sample.flag_hints} envs={sample.envs} on={sample.flags_on} rollout={sample.flag_rollout} />
      <FeatureFlags flags={sample.flags} hints={sample.flag_hints} envs={sample.envs} on={sample.flags_on} rollout={sample.flag_rollout} variant="dot" />
    </View>
  );
}
