import { View } from "nsh";
import { MasteringChain } from "ely/audio";
import { sample } from "../samples/audio";

/** 1382 MasteringChain: the final steps on the master: the chain from EQ to limiter with what each does, the loudness readings, and a key to compare with the unmastered mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <MasteringChain stages={sample.master_stages} notes={sample.master_notes} current={2} readings={sample.master_readings} />
      <MasteringChain stages={sample.master_stages} notes={sample.master_notes} current={3} readings={sample.master_readings} pressed variant="row" />
    </View>
  );
}
