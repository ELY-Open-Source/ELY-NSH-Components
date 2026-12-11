import { View } from "nsh";
import { RegenerateControls } from "ely/ai";
import { sample } from "../samples/ai";

/** 2537 RegenerateControls: the controls under a reply: which version of it you are on, a key to write it again or rewrite it shorter, longer or plainer, and a key to copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RegenerateControls text={sample.stream_done} version={2} versions={3} />
      <RegenerateControls text={sample.stream_done} version={1} versions={1} variant="primary" />
    </View>
  );
}
