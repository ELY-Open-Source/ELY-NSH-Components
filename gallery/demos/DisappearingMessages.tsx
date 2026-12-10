import { View } from "nsh";
import { DisappearingMessages } from "ely/social";

/** 1940 DisappearingMessages: messages that delete themselves: a switch, a drum to pick how long they last, and a note of what the timer covers. */
export function Demo() {
  return (
    <View class="gap-6">
      <DisappearingMessages checked={true} span={1} />
      <DisappearingMessages checked={false} span={2} variant="flat" />
    </View>
  );
}
