import { View } from "nsh";
import { GroupBuyCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0673 GroupBuyCard: a group deal: the group price against the solo price, who has joined as avatars, how many more are needed, time left, and keys to join or invite. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupBuyCard names={sample.reviewers} needed={5} ends={Date.now() + 7 * 3600e3} price={sample.prices[2]} solo={sample.was[2]} />
      <GroupBuyCard names={sample.reviewers} needed={3} ends={Date.now() + 7 * 3600e3} price={sample.prices[2]} solo={sample.was[2]} variant="row" />
    </View>
  );
}
