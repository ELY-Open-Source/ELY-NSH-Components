import { View } from "nsh";
import { VoiceAssistantBar } from "ely/home";

/** 1536 VoiceAssistantBar: the voice bar: a key to listen, the assistant's last reply, and a field to type a request instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceAssistantBar reply="The porch light is off." />
      <VoiceAssistantBar live reply="Listening…" variant="card" />
    </View>
  );
}
