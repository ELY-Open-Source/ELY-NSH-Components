import { View } from "nsh";
import { CardRewardsPanel } from "ely/banking";
import { sample } from "../samples/banking";

/** 0522 CardRewardsPanel: reward points in a segment window, the bar to the next tier, the ways to spend them listed and one redeemed with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardRewardsPanel points={18420} next={25000} options={sample.reward_options} costs={sample.reward_costs} />
      <CardRewardsPanel points={18420} next={25000} options={sample.reward_options} costs={sample.reward_costs} variant="lcd" />
    </View>
  );
}
