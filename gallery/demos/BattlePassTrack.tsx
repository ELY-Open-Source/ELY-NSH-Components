import { View } from "nsh";
import { BattlePassTrack } from "ely/game";
import { sample } from "../samples/game";

/** 2157 BattlePassTrack: the pass's reward track: each level with its free reward above and premium reward below, the level reached, and keys to claim what is unlocked. */
export function Demo() {
  return (
    <View class="gap-6">
      <BattlePassTrack free={sample.free_rewards} paid={sample.paid_rewards} level={4} claimed={[0, 1]} premium />
      <BattlePassTrack free={sample.free_rewards} paid={sample.paid_rewards} level={2} variant="outline" />
    </View>
  );
}
