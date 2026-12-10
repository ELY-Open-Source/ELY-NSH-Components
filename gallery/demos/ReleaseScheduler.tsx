import { View } from "nsh";
import { ReleaseScheduler } from "ely/audio";
import { sample } from "../samples/audio";

/** 1385 ReleaseScheduler: planning a release: the release date, the stores to send it to, a countdown to the day, and a key to schedule it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReleaseScheduler date="2027-01-15" stores={sample.stores} chosen={sample.stores} target={sample.release_at} />
      <ReleaseScheduler date="2027-02-02" stores={sample.stores} chosen={sample.stores_chosen} target={sample.release_at} variant="inline" />
    </View>
  );
}
