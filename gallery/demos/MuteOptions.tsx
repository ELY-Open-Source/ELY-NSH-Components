import { View } from "nsh";
import { MuteOptions } from "ely/social";
import { sample } from "../samples/social";

/** 1945 MuteOptions: quieting a chat: for how long, what to quiet among messages, calls and mentions, and the mute key. */
export function Demo() {
  return (
    <View class="gap-6">
      <MuteOptions name={sample.group_name} />
      <MuteOptions name={sample.chat_names[0]} variant="card" />
    </View>
  );
}
