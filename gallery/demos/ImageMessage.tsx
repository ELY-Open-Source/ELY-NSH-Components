import { View } from "nsh";
import { ImageMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1847 ImageMessage: a photo sent in a chat: the picture at its ratio with its caption, the time and delivery under it, and a press that opens it full screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImageMessage src={sample.photo} caption={sample.photo_caption} ratio={1.5} time="10:02" />
      <ImageMessage src={sample.photo} caption="" ratio={1} time="10:03" variant="bleed" />
    </View>
  );
}
