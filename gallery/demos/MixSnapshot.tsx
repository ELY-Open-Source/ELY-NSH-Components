import { View } from "nsh";
import { MixSnapshot } from "ely/audio";
import { sample } from "../samples/audio";

/** 1307 MixSnapshot: saved states of the mix: the list of snapshots with when each was saved, keys to recall or save, and an A/B key to compare with the current mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <MixSnapshot names={sample.snapshot_names} times={sample.snapshot_times} current={2} />
      <MixSnapshot names={sample.snapshot_names} times={sample.snapshot_times} variant="ledger" />
    </View>
  );
}
