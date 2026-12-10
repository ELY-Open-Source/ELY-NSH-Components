import { signal, View } from "nsh";
import { VoiceCommandOverlay } from "ely/car";
import { Button } from "ely/ui";
import { sample } from "../samples/car";

/** 1668 VoiceCommandOverlay: the voice assistant over the screen: the listening dots, what was heard so far, things to try, and a key to stop. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.voice_open} onPress={() => open.set(true)} /> <VoiceCommandOverlay open={open()} heard={sample.voice_heard} onStop={() => open.set(false)} /></View>);
}
