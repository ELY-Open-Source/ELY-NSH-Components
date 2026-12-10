import { View } from "nsh";
import { ViewerCount } from "ely/video";
import { sample } from "../samples/video";

/** 1489 ViewerCount: who is watching: the count with its change and trend, and the latest people to join. */
export function Demo() {
  return (
    <View class="gap-6">
      <ViewerCount count="1,284" change="+12%" trend={sample.viewer_trend} joined={sample.chat_authors} />
      <ViewerCount count="312" change="-4%" trend={sample.viewer_trend} joined={sample.chat_authors} variant="ink" />
    </View>
  );
}
