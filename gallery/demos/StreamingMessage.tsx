import { View } from "nsh";
import { StreamingMessage } from "ely/ai";
import { sample } from "../samples/ai";

/** 2529 StreamingMessage: a reply still being written: the text so far with the speed in tokens a second, a lamp lit while it streams, and a key to stop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreamingMessage author={sample.agent_name} text={sample.stream_text} running tokens={48} />
      <StreamingMessage author={sample.agent_name} text={sample.stream_done} tokens={51} variant="note" />
    </View>
  );
}
