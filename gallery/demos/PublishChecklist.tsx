import { View } from "nsh";
import { PublishChecklist } from "ely/media";
import { sample } from "../samples/media";

/** 2070 PublishChecklist: the checks before a story goes out: each with a tick, how many are done, the ones still open called out, and a publish key that waits for the required ones. */
export function Demo() {
  return (
    <View class="gap-6">
      <PublishChecklist items={sample.checks} required={[0, 1, 2, 4]} />
      <PublishChecklist items={sample.checks} required={[0, 1, 2, 4]} variant="cells" />
    </View>
  );
}
