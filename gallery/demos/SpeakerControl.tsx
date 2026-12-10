import { View } from "nsh";
import { SpeakerControl } from "ely/home";

/** 1512 SpeakerControl: a speaker: what plays with its transport and rail, and the volume. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeakerControl title="Morning Radio" playing at={42} duration={180} volume={40} />
      <SpeakerControl title="Rain Sounds" at={0} duration={3600} volume={20} variant="meter" />
    </View>
  );
}
