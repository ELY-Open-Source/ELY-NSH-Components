import { View } from "nsh";
import { RenderQueue } from "ely/video";
import { sample } from "../samples/video";

/** 1476 RenderQueue: the renders waiting: each job with its preset, state and time, and keys to start, pause or clear done jobs. */
export function Demo() {
  return (
    <View class="gap-6">
      <RenderQueue jobs={sample.render_jobs} />
      <RenderQueue jobs={sample.render_jobs} variant="ledger" />
    </View>
  );
}
